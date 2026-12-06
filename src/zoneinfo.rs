//! Real system-timezone management: validates zone names against a
//! zoneinfo database and applies the Debian layout — `/etc/localtime`
//! symlink plus `/etc/timezone` text file.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Error applying or inspecting the system timezone.
#[derive(Debug)]
pub enum TzError {
    /// Zone name is unsafe (absolute, `..`, or contains odd components).
    UnsafeZone(String),
    /// Zone does not exist under the zoneinfo database.
    UnknownZone(String),
    /// Zoneinfo database path is not a directory.
    NoZoneinfo(PathBuf),
    /// Filesystem failure.
    Io(io::Error),
}

impl std::fmt::Display for TzError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsafeZone(z) => write!(f, "unsafe timezone name: {z}"),
            Self::UnknownZone(z) => write!(f, "unknown timezone: {z}"),
            Self::NoZoneinfo(p) => write!(f, "no zoneinfo database at {}", p.display()),
            Self::Io(e) => write!(f, "{e}"),
        }
    }
}
impl std::error::Error for TzError {}
impl From<io::Error> for TzError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// Ensure `zone` is a relative path of normal components and resolves
/// to an existing file under `zoneinfo_root`.
pub fn validate_zone(zoneinfo_root: &Path, zone: &str) -> Result<PathBuf, TzError> {
    let rel = Path::new(zone);
    if zone.is_empty()
        || rel.is_absolute()
        || rel.components().any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(TzError::UnsafeZone(zone.to_string()));
    }
    if !zoneinfo_root.is_dir() {
        return Err(TzError::NoZoneinfo(zoneinfo_root.to_path_buf()));
    }
    let target = zoneinfo_root.join(rel);
    match fs::metadata(&target) {
        Ok(md) if md.is_file() => Ok(target),
        _ => Err(TzError::UnknownZone(zone.to_string())),
    }
}

/// Apply `zone`: point `etc_dir/localtime` at the zoneinfo file and
/// record the name in `etc_dir/timezone`. `zoneinfo_root` is joined
/// into the symlink as a relative target when possible.
pub fn set_timezone(zoneinfo_root: &Path, zone: &str, etc_dir: &Path) -> Result<(), TzError> {
    let target = validate_zone(zoneinfo_root, zone)?;
    fs::create_dir_all(etc_dir)?;

    let localtime = etc_dir.join("localtime");
    if localtime.symlink_metadata().is_ok() {
        fs::remove_file(&localtime)?;
    }
    let link_target = match target.strip_prefix("/") {
        Ok(rel) => Path::new("/").join(rel),
        Err(_) => target.clone(),
    };
    std::os::unix::fs::symlink(&link_target, &localtime)?;

    fs::write(etc_dir.join("timezone"), format!("{zone}\n"))?;
    Ok(())
}

/// Current zone name: `/etc/timezone` first, else the `/etc/localtime`
/// symlink target stripped of the zoneinfo prefix.
pub fn current_timezone(zoneinfo_root: &Path, etc_dir: &Path) -> Option<String> {
    let tz_file = etc_dir.join("timezone");
    if let Ok(text) = fs::read_to_string(&tz_file) {
        let name = text.trim();
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    let link = fs::read_link(etc_dir.join("localtime")).ok()?;
    let text = link.to_string_lossy();
    let stripped = text
        .strip_prefix(zoneinfo_root.to_string_lossy().as_ref())
        .or_else(|| text.strip_prefix('/'))
        .unwrap_or(&text);
    let stripped = stripped.trim_start_matches('/');
    if stripped.is_empty() {
        None
    } else {
        Some(stripped.to_string())
    }
}

/// List all zone names available under `zoneinfo_root` (files only,
/// skipping `posix`/`right`/`Etc` special trees is left to callers).
pub fn list_zones(zoneinfo_root: &Path) -> io::Result<Vec<String>> {
    let mut out = Vec::new();
    if !zoneinfo_root.is_dir() {
        return Ok(out);
    }
    let mut stack = vec![zoneinfo_root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            let ft = entry.file_type()?;
            if ft.is_dir() {
                stack.push(path);
            } else if ft.is_file() {
                if let Ok(rel) = path.strip_prefix(zoneinfo_root) {
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let zi = tmp.path().join("zoneinfo");
        let etc = tmp.path().join("etc");
        fs::create_dir_all(zi.join("Europe")).unwrap();
        fs::write(zi.join("Europe/Berlin"), b"tzdata").unwrap();
        fs::write(zi.join("UTC"), b"tzdata").unwrap();
        (tmp, zi, etc)
    }

    #[test]
    fn set_writes_symlink_and_timezone_file_aaa() {
        let (_t, zi, etc) = fixture();
        set_timezone(&zi, "Europe/Berlin", &etc).unwrap();
        let link = fs::read_link(etc.join("localtime")).unwrap();
        assert!(link.ends_with("Europe/Berlin"));
        assert_eq!(
            fs::read_to_string(etc.join("timezone")).unwrap(),
            "Europe/Berlin\n"
        );
        assert_eq!(
            current_timezone(&zi, &etc).as_deref(),
            Some("Europe/Berlin")
        );
    }

    #[test]
    fn set_rejects_traversal_aaa() {
        let (_t, zi, etc) = fixture();
        assert!(matches!(
            set_timezone(&zi, "../etc/passwd", &etc),
            Err(TzError::UnsafeZone(_))
        ));
        assert!(matches!(
            set_timezone(&zi, "/etc/passwd", &etc),
            Err(TzError::UnsafeZone(_))
        ));
    }

    #[test]
    fn set_rejects_unknown_zone_aaa() {
        let (_t, zi, etc) = fixture();
        assert!(matches!(
            set_timezone(&zi, "Mars/Olympus", &etc),
            Err(TzError::UnknownZone(_))
        ));
    }

    #[test]
    fn set_replaces_existing_symlink_aaa() {
        let (_t, zi, etc) = fixture();
        set_timezone(&zi, "UTC", &etc).unwrap();
        set_timezone(&zi, "Europe/Berlin", &etc).unwrap();
        let link = fs::read_link(etc.join("localtime")).unwrap();
        assert!(link.ends_with("Europe/Berlin"));
    }

    #[test]
    fn list_zones_finds_nested_aaa() {
        let (_t, zi, _etc) = fixture();
        let zones = list_zones(&zi).unwrap();
        assert_eq!(zones, vec!["Europe/Berlin".to_string(), "UTC".to_string()]);
    }
}
