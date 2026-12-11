use std::ffi::{CStr, CString};
use std::io;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;

use defalts_steam_cloud_manager::save_download;
use steamworks::{AppId, Client, SteamAPIInitError, SteamId, sys};

#[derive(Debug)]
pub enum CloudError {
    Initialization {
        app_id: NonZeroU32,
        source: SteamAPIInitError,
    },
    WrongApp {
        requested: NonZeroU32,
        actual: u32,
    },
    Offline,
    MissingLicense(NonZeroU32),
    StorageUnavailable,
    ListingUnavailable,
    ListingChanged,
    InvalidRemoteName,
    OutOfMemory,
    IncompleteRead,
    Save {
        path: PathBuf,
        source: io::Error,
    },
    CloudDisabled,
    DeleteRejected,
    SessionChanged,
    InvalidName,
    FileChanged,
    NotConnected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloudFile {
    pub name: String,
    pub size: i32,
    pub modified_at: i64,
    pub persisted: bool,
}

pub struct Snapshot {
    pub app_id: NonZeroU32,
    pub files: Vec<CloudFile>,
    pub quota: Option<(u64, u64)>,
    pub cloud_enabled: bool,
}

pub struct CloudSession {
    storage: NonNull<sys::ISteamRemoteStorage>,
    client: Client,
    app_id: NonZeroU32,
    account: SteamId,
}

impl CloudSession {
    pub fn connect(app_id: NonZeroU32) -> Result<Self, CloudError> {
        let requested_app = AppId(app_id.get());
        let client = Client::init_app(requested_app)
            .map_err(|source| CloudError::Initialization { app_id, source })?;
        let actual_app = client.utils().app_id();
        if actual_app != requested_app {
            return Err(CloudError::WrongApp {
                requested: app_id,
                actual: actual_app.0,
            });
        }
        let user = client.user();
        if !user.logged_on() {
            return Err(CloudError::Offline);
        }
        if !client.apps().is_subscribed() {
            return Err(CloudError::MissingLicense(app_id));
        }
        // SAFETY: The client initialized Steamworks and keeps the interface alive.
        let storage = NonNull::new(unsafe { sys::SteamAPI_SteamRemoteStorage_v016() })
            .ok_or(CloudError::StorageUnavailable)?;

        Ok(Self {
            storage,
            client,
            app_id,
            account: user.steam_id(),
        })
    }

    pub fn run_callbacks(&self) {
        self.client.run_callbacks();
    }

    pub fn snapshot(&self) -> Result<Snapshot, CloudError> {
        self.check_account()?;
        let storage = self.storage.as_ptr();
        // SAFETY: The storage interface is valid for the lifetime of this session.
        let count = unsafe { sys::SteamAPI_ISteamRemoteStorage_GetFileCount(storage) };
        if count < 0 {
            return Err(CloudError::ListingUnavailable);
        }
        let mut files = Vec::new();
        for index in 0..count {
            let mut size = 0;
            // SAFETY: The output points to an initialized i32. A non-null name is a
            // C string owned by Steam, copied before the next SDK call.
            let name = unsafe {
                let name =
                    sys::SteamAPI_ISteamRemoteStorage_GetFileNameAndSize(storage, index, &mut size);
                if name.is_null() {
                    return Err(CloudError::ListingChanged);
                }
                CStr::from_ptr(name).to_owned()
            };
            let display_name = name.to_str().map_err(|_| CloudError::InvalidRemoteName)?;
            if display_name.is_empty() || size < 0 {
                return Err(CloudError::ListingChanged);
            }
            let file = self.client.remote_storage().file(display_name);
            files.push(CloudFile {
                name: display_name.to_owned(),
                size,
                modified_at: file.timestamp(),
                persisted: file.is_persisted(),
            });
        }
        files.sort_unstable_by(|left, right| left.name.cmp(&right.name));
        let mut total = 0;
        let mut available = 0;
        // SAFETY: Both output pointers address writable u64 values.
        let has_quota = unsafe {
            sys::SteamAPI_ISteamRemoteStorage_GetQuota(storage, &mut total, &mut available)
        };
        Ok(Snapshot {
            app_id: self.app_id,
            files,
            quota: has_quota.then(|| (total.saturating_sub(available), total)),
            cloud_enabled: self.cloud_enabled(),
        })
    }

    pub fn download(&self, file: &CloudFile, destination: &Path) -> Result<(), CloudError> {
        self.check_account()?;
        let name = self.verify_file(file)?;
        let mut data = Vec::new();
        data.try_reserve_exact(file.size as usize)
            .map_err(|_| CloudError::OutOfMemory)?;
        data.resize(file.size as usize, 0);
        if !data.is_empty() {
            // SAFETY: The interface is live, name is NUL-terminated and the buffer
            // is writable for exactly file.size bytes.
            let read = unsafe {
                sys::SteamAPI_ISteamRemoteStorage_FileRead(
                    self.storage.as_ptr(),
                    name.as_ptr(),
                    data.as_mut_ptr().cast(),
                    file.size,
                )
            };
            if read != file.size {
                return Err(CloudError::IncompleteRead);
            }
        }
        self.check_account()?;
        self.verify_file(file)?;
        save_download(data.as_slice(), file.size as u64, destination).map_err(|source| {
            CloudError::Save {
                path: destination.to_owned(),
                source,
            }
        })
    }

    pub fn delete(&self, file: &CloudFile) -> Result<(), CloudError> {
        self.check_account()?;
        if !self.cloud_enabled() {
            return Err(CloudError::CloudDisabled);
        }
        self.verify_file(file)?;
        if !self.client.remote_storage().file(&file.name).delete() {
            return Err(CloudError::DeleteRejected);
        }
        Ok(())
    }

    fn cloud_enabled(&self) -> bool {
        let storage = self.client.remote_storage();
        storage.is_cloud_enabled_for_account() && storage.is_cloud_enabled_for_app()
    }

    fn check_account(&self) -> Result<(), CloudError> {
        let user = self.client.user();
        if !user.logged_on() || user.steam_id() != self.account {
            return Err(CloudError::SessionChanged);
        }
        Ok(())
    }

    fn verify_file(&self, file: &CloudFile) -> Result<CString, CloudError> {
        let name = CString::new(file.name.as_str()).map_err(|_| CloudError::InvalidName)?;
        let handle = self.client.remote_storage().file(&file.name);
        // SAFETY: The active session owns the interface and name is NUL-terminated.
        let size = unsafe {
            sys::SteamAPI_ISteamRemoteStorage_GetFileSize(self.storage.as_ptr(), name.as_ptr())
        };
        if !handle.exists()
            || size != file.size
            || handle.timestamp() != file.modified_at
            || handle.is_persisted() != file.persisted
        {
            return Err(CloudError::FileChanged);
        }
        Ok(name)
    }
}
