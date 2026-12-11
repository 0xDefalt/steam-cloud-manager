use std::cmp::Ordering;
use std::io::{self, Read};
use std::num::NonZeroU32;
use std::path::Path;

pub fn parse_app_id(input: &str) -> Option<NonZeroU32> {
    let input = input.trim();
    if !input.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    input.parse().ok()
}

pub fn download_file_name(remote_name: &str) -> &str {
    let name = remote_name.rsplit(['/', '\\']).next().unwrap_or_default();
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        matches!(
            stem.strip_prefix(prefix),
            Some("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
        )
    });
    if name.is_empty()
        || name.ends_with([' ', '.'])
        || name
            .chars()
            .any(|character| character.is_control() || "<>:\"|?*".contains(character))
        || reserved
    {
        "save.dat"
    } else {
        name
    }
}

pub fn save_download(source: impl Read, size: u64, path: &Path) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    let written = io::copy(&mut source.take(size.saturating_add(1)), &mut temporary)?;
    match written.cmp(&size) {
        Ordering::Less => {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "arquivo incompleto",
            ));
        }
        Ordering::Greater => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "arquivo maior que o esperado",
            ));
        }
        Ordering::Equal => {}
    }
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn app_id_requires_decimal_digits_and_a_nonzero_u32() {
        assert_eq!(parse_app_id(" 632360 ").map(NonZeroU32::get), Some(632360));
        assert_eq!(
            parse_app_id("4294967295").map(NonZeroU32::get),
            Some(u32::MAX)
        );
        for invalid in ["", "0", "-1", "+123", "4.80", "4294967296"] {
            assert_eq!(parse_app_id(invalid), None, "invalid input: {invalid}");
        }
    }

    #[test]
    fn download_suggestion_uses_the_file_name_and_rejects_windows_special_names() {
        assert_eq!(download_file_name(r"nested/folder\save.dat"), "save.dat");
        assert_eq!(download_file_name("profile/slot1.sav"), "slot1.sav");
        for invalid in ["folder/", "..", "CON.txt", "name:stream", "name. "] {
            assert_eq!(
                download_file_name(invalid),
                "save.dat",
                "invalid name: {invalid}"
            );
        }
    }

    #[test]
    fn a_complete_download_replaces_the_chosen_file_with_the_exact_bytes() -> io::Result<()> {
        let folder = tempfile::tempdir()?;
        let destination = folder.path().join("backup.sav");
        fs::write(&destination, b"original")?;

        save_download(&b"\0new\xff"[..], 5, &destination)?;

        assert_eq!(fs::read(&destination)?, b"\0new\xff");
        assert_eq!(fs::read_dir(&folder)?.count(), 1);
        Ok(())
    }

    #[test]
    fn a_truncated_download_preserves_the_existing_backup() -> io::Result<()> {
        let folder = tempfile::tempdir()?;
        let destination = folder.path().join("backup.sav");
        fs::write(&destination, b"original")?;

        let error = save_download(&b"partial"[..], 10, &destination).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
        assert_eq!(fs::read(&destination)?, b"original");
        assert_eq!(fs::read_dir(&folder)?.count(), 1);
        Ok(())
    }

    #[test]
    fn a_zero_byte_download_creates_an_empty_file() -> io::Result<()> {
        let folder = tempfile::tempdir()?;
        let destination = folder.path().join("empty.sav");

        save_download(io::empty(), 0, &destination)?;

        assert_eq!(fs::metadata(destination)?.len(), 0);
        Ok(())
    }
}
