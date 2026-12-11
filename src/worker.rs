use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::cloud::{CloudError, CloudFile, CloudSession, Snapshot};

pub enum Request {
    Connect(NonZeroU32),
    Disconnect,
    Refresh,
    Download(CloudFile, PathBuf),
    Delete(Vec<CloudFile>),
    Stop,
}

pub enum Change {
    Connected(Snapshot),
    Disconnected,
    Refreshed(Snapshot),
    Downloaded(PathBuf),
    Deleted {
        count: usize,
        failures: Vec<(String, CloudError)>,
        snapshot: Result<Snapshot, CloudError>,
    },
}

pub struct Worker {
    pub requests: Sender<Request>,
    pub replies: Receiver<Result<Change, CloudError>>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn start(ctx: eframe::egui::Context) -> std::io::Result<Self> {
        let (request_tx, request_rx) = mpsc::channel();
        let (reply_tx, reply_rx) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("steamworks".into())
            .spawn(move || {
                let mut session = None;
                loop {
                    if let Some(session) = &session {
                        CloudSession::run_callbacks(session);
                    }
                    match request_rx.recv_timeout(Duration::from_millis(100)) {
                        Ok(Request::Stop) | Err(RecvTimeoutError::Disconnected) => break,
                        Ok(request) => {
                            let result = handle(request, &mut session);
                            if reply_tx.send(result).is_err() {
                                break;
                            }
                            ctx.request_repaint();
                        }
                        Err(RecvTimeoutError::Timeout) => continue,
                    }
                }
            })?;
        Ok(Self {
            requests: request_tx,
            replies: reply_rx,
            thread: Some(thread),
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.requests.send(Request::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn handle(request: Request, session: &mut Option<CloudSession>) -> Result<Change, CloudError> {
    match request {
        Request::Connect(app_id) => {
            *session = None;
            let active = CloudSession::connect(app_id)?;
            let snapshot = active.snapshot()?;
            *session = Some(active);
            Ok(Change::Connected(snapshot))
        }
        Request::Disconnect | Request::Stop => {
            *session = None;
            Ok(Change::Disconnected)
        }
        Request::Refresh => {
            let active = session.as_ref().ok_or(CloudError::NotConnected)?;
            Ok(Change::Refreshed(active.snapshot()?))
        }
        Request::Download(file, destination) => {
            let active = session.as_ref().ok_or(CloudError::NotConnected)?;
            active.download(&file, &destination)?;
            Ok(Change::Downloaded(destination))
        }
        Request::Delete(files) => {
            let active = session.as_ref().ok_or(CloudError::NotConnected)?;
            let mut count = 0;
            let mut failures = Vec::new();
            for file in files {
                match active.delete(&file) {
                    Ok(()) => count += 1,
                    Err(error) => failures.push((file.name, error)),
                }
            }
            Ok(Change::Deleted {
                count,
                failures,
                snapshot: active.snapshot(),
            })
        }
    }
}
