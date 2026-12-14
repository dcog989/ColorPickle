use std::io::Write;
use std::mem::DropGuard;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};

const BROKEN_SUFFIX: &str = ".broken";
const TMP_SUFFIX: &str = ".tmp";

static TEMPORARY_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Reads a TOML document from `path`, falling back to `T::default()` when the
/// file is absent, unreadable or malformed. A malformed or non-UTF-8 file is
/// moved aside first, so the next save cannot silently overwrite what the user
/// wrote.
pub fn load<T: Default + DeserializeOwned>(path: &Path) -> T {
    if !path.exists() {
        return T::default();
    }
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {
            // Not UTF-8, so the parser never runs; keep the bytes.
            let aside = set_aside(path);
            tracing::warn!(
                ?error,
                path = %path.display(),
                aside = %aside.display(),
                "file is not valid UTF-8; using defaults"
            );
            return T::default();
        }
        Err(error) => {
            tracing::warn!(
                ?error,
                path = %path.display(),
                "failed to read the file; using defaults"
            );
            return T::default();
        }
    };
    match toml::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            let aside = set_aside(path);
            tracing::warn!(
                ?error,
                path = %path.display(),
                aside = %aside.display(),
                "failed to parse the file; using defaults"
            );
            T::default()
        }
    }
}

fn set_aside(path: &Path) -> PathBuf {
    // A second corruption must not replace the first backup.
    let mut aside = with_suffix(path, BROKEN_SUFFIX);
    let mut sequence = 0_u32;
    while aside.exists() {
        sequence += 1;
        aside = with_suffix(path, &format!("{BROKEN_SUFFIX}.{sequence}"));
    }
    if let Err(error) = std::fs::rename(path, &aside) {
        tracing::warn!(?error, path = %path.display(), "failed to move the file aside");
    }
    aside
}

/// Writes `value` to `path` as TOML, replacing the file in one step so a crash
/// or a full disk cannot leave a half-written file behind: the temp file is
/// flushed to disk before the rename makes it visible.
pub fn save<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let text = toml::to_string_pretty(value).context("failed to serialize")?;
    // Removes the temp file on every failure path, so a failed save leaves nothing behind.
    let temporary = DropGuard::new(temporary_file_path(path), |temporary| {
        let _ = std::fs::remove_file(temporary);
    });
    let mut file = std::fs::File::create(temporary.as_path())
        .with_context(|| format!("failed to write {}", temporary.display()))?;
    file.write_all(text.as_bytes())
        .with_context(|| format!("failed to write {}", temporary.display()))?;
    file.sync_all()
        .with_context(|| format!("failed to flush {}", temporary.display()))?;
    drop(file);
    std::fs::rename(temporary.as_path(), path)
        .with_context(|| format!("failed to replace {}", path.display()))?;
    DropGuard::dismiss(temporary);
    flush_directory(path);
    Ok(())
}

/// Flushes the directory entry the rename created, so a power loss after a
/// successful save cannot drop it. Best effort: the file is already replaced,
/// and some filesystems refuse to sync a directory.
fn flush_directory(path: &Path) {
    let Some(directory) = path.parent() else {
        return;
    };
    let result = std::fs::File::open(directory).and_then(|file| file.sync_all());
    if let Err(error) = result {
        tracing::debug!(?error, directory = %directory.display(), "failed to flush the directory");
    }
}

/// A temp path unique to this write, so two processes saving at once never
/// truncate or rename each other's file.
fn temporary_file_path(path: &Path) -> PathBuf {
    let sequence = TEMPORARY_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let suffix = format!(".{}.{sequence}{TMP_SUFFIX}", std::process::id());
    with_suffix(path, &suffix)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::{load, save};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(default)]
    struct Document {
        value: u8,
    }

    fn temporary_path(name: &str) -> std::path::PathBuf {
        let directory =
            std::env::temp_dir().join(format!("colorpickle-persist-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        directory.join("document.toml")
    }

    #[test]
    fn round_trips_through_a_file() {
        let path = temporary_path("round-trip");
        let document = Document { value: 7 };

        save(&path, &document).unwrap();

        assert_eq!(load::<Document>(&path), document);
        assert_eq!(
            load::<Document>(&path.with_file_name("absent.toml")),
            Document::default()
        );

        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn falls_back_to_defaults_on_malformed_toml() {
        let path = temporary_path("malformed");
        std::fs::write(&path, "value = ").unwrap();

        assert_eq!(load::<Document>(&path), Document::default());
        // The user's text is kept, so the next save cannot destroy it.
        assert!(!path.exists());
        let aside = path.with_extension("toml.broken");
        assert_eq!(std::fs::read_to_string(&aside).unwrap(), "value = ");

        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn moves_a_non_utf8_file_aside() {
        let path = temporary_path("non-utf8");
        std::fs::write(&path, b"value = \xff\n").unwrap();

        assert_eq!(load::<Document>(&path), Document::default());
        // The bytes cannot be parsed, but the next save must not overwrite them.
        assert!(!path.exists());
        let aside = path.with_extension("toml.broken");
        assert_eq!(std::fs::read(&aside).unwrap(), b"value = \xff\n");

        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn gives_every_write_its_own_temporary_file() {
        let path = temporary_path("unique");
        let first = super::temporary_file_path(&path);
        let second = super::temporary_file_path(&path);

        assert_ne!(first, second);
        assert!(
            first
                .to_string_lossy()
                .contains(&std::process::id().to_string())
        );
    }

    #[test]
    fn a_failed_save_leaves_no_temporary_file() {
        let path = temporary_path("failed-save");
        // Renaming a file onto a directory fails, after the temp file has been written.
        std::fs::create_dir(&path).unwrap();

        assert!(save(&path, &Document { value: 7 }).is_err());

        let names: Vec<String> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["document.toml"]);

        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_second_corruption_keeps_the_first_backup() {
        let path = temporary_path("broken-twice");
        std::fs::write(&path, "value = ").unwrap();
        assert_eq!(load::<Document>(&path), Document::default());
        std::fs::write(&path, "value = ").unwrap();
        assert_eq!(load::<Document>(&path), Document::default());

        let first = path.with_extension("toml.broken");
        let second = path.with_extension("toml.broken.1");
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "value = ");
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "value = ");

        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
