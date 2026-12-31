//! Shared core for the NeuGI MotherShip Rust ecosystem.
//! One contract for every lane: argv only, secrets scrubbed, hashes
//! everywhere, atomic state, JSON in and out.

use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex(&h.finalize())
}

pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let data = fs::read(path)?;
    Ok(sha256_hex(&data))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// Secret-shaped environment keys never reach a child process or a plan.
pub fn is_secret_key(key: &str) -> bool {
    let k = key.to_ascii_uppercase();
    ["KEY", "TOKEN", "SECRET", "PASSWORD", "PASSWD", "AUTH", "CREDENTIAL", "PRIVATE", "BEARER", "SESSION", "COOKIE"]
        .iter()
        .any(|needle| k.contains(needle))
}

/// Environment for a child: inherited minus secrets, plus explicit extras
/// (extras that look secret are refused by callers before this point).
pub fn scrubbed_env(extra: &[(String, String)]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = std::env::vars()
        .filter(|(k, _)| !is_secret_key(k))
        .collect();
    for (k, v) in extra {
        out.retain(|(ek, _)| ek != k);
        out.push((k.clone(), v.clone()));
    }
    out
}

/// Atomic file replace: write temp in same dir, fsync, rename, fsync dir.
pub fn atomic_write(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    if let Some(parent) = path.parent() {
        if let Ok(dir) = fs::File::open(parent) {
            let _ = dir.sync_all();
        }
    }
    Ok(())
}

/// Resolve `rel` inside `root`; refuse absolute paths and escapes,
/// including through symlinks that already exist.
pub fn confined(root: &Path, rel: &Path) -> Result<PathBuf, String> {
    if rel.is_absolute() {
        return Err(format!("absolute path refused: {}", rel.display()));
    }
    let root_c = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let joined = root_c.join(rel);
    // Canonicalize the deepest existing ancestor, then re-append the rest.
    let mut existing = joined.clone();
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    while !existing.exists() {
        match existing.file_name() {
            Some(name) => {
                rest.push(name.to_os_string());
                existing.pop();
            }
            None => break,
        }
    }
    let mut resolved = existing.canonicalize().unwrap_or(existing);
    for part in rest.iter().rev() {
        if part == ".." {
            resolved.pop();
        } else if part != "." {
            resolved.push(part);
        }
    }
    if resolved.starts_with(&root_c) {
        Ok(resolved)
    } else {
        Err(format!("path escapes root: {}", rel.display()))
    }
}

/// Walk a directory recursively, sorted relative paths, symlinks refused.
pub fn walk_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    fn rec(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .map_err(|e| e.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let ft = entry.file_type().map_err(|e| e.to_string())?;
            if ft.is_symlink() {
                return Err(format!("symlink refused: {}", path.display()));
            } else if ft.is_dir() {
                rec(&path, root, out)?;
            } else if ft.is_file() {
                out.push(path.strip_prefix(root).unwrap().to_path_buf());
            }
        }
        Ok(())
    }
    rec(root, root, &mut out)?;
    out.sort();
    Ok(out)
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Peak RSS of this process in KiB (Linux /proc), 0 elsewhere.
pub fn peak_rss_kib() -> u64 {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse().ok())
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn secret_keys_detected() {
        assert!(is_secret_key("OPENAI_API_KEY"));
        assert!(is_secret_key("board_token"));
        assert!(!is_secret_key("PATH"));
        assert!(!is_secret_key("HOME"));
    }

    #[test]
    fn confined_refuses_escape() {
        let dir = std::env::temp_dir().join(format!("shipcore-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert!(confined(&dir, Path::new("a/b.txt")).is_ok());
        assert!(confined(&dir, Path::new("../evil")).is_err());
        assert!(confined(&dir, Path::new("/etc/passwd")).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
