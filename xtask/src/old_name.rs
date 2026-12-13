//! The product was called Siftshot until 2026-12-05, then Shotseer until 2026-12-13 (renamed from Shotseer to
//! Emba). The build Mac's signing record moves once, so every build keeps signing with the same identity (macOS
//! keeps the app's privacy permissions and keychain access only for a stable signature). The certificate itself
//! ("Siftshot Local Build" or "Shotseer Local Build" if this Mac made one) stays: the record names it by its hash.
//!
//! This file names the old paths on purpose: `scripts/rename-to-emba.py` leaves it alone.

use std::path::{Path, PathBuf};

/// The record's old names, newest first.
const OLD: [&str; 2] = [".shotseer-signing", ".siftshot-signing"];

/// `~/.emba-signing`, moved from the newest old record there when it doesn't exist.
pub fn signing_record(home: &Path) -> PathBuf {
    let new = home.join(".emba-signing");
    if new.exists() {
        return new;
    }
    let Some(old) = OLD.iter().map(|o| home.join(o)).find(|o| o.is_file()) else { return new };
    match std::fs::rename(&old, &new) {
        Ok(()) => eprintln!("moved {} to {} (renamed to Emba)", old.display(), new.display()),
        Err(e) => {
            eprintln!("couldn't move {} to {}: {e}; using it where it is", old.display(), new.display());
            return old;
        }
    }
    new
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_signing_record_moves_once() {
        for (old, other) in [(".siftshot-signing", None), (".shotseer-signing", Some(".siftshot-signing"))] {
            let d = std::env::temp_dir().join(format!("xtask-signing-record-{}-{old}", std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(old), "ABC\n").unwrap();
            if let Some(o) = other {
                std::fs::write(d.join(o), "OLDER\n").unwrap();
            }
            let r = super::signing_record(&d);
            assert_eq!(r, d.join(".emba-signing"));
            assert_eq!(std::fs::read_to_string(&r).unwrap(), "ABC\n", "the newest record moves");
            assert!(!d.join(old).exists());
            assert_eq!(super::signing_record(&d), r);
            std::fs::remove_dir_all(&d).unwrap();
        }
    }
}
