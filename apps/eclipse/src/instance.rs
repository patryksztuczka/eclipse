use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;
use std::sync::OnceLock;

static HELD: OnceLock<File> = OnceLock::new();

pub fn is_the_first() -> bool {
    let Some(path) = crate::settings::lock_file() else {
        return true;
    };
    match claim(&path) {
        Ok(Some(file)) => {
            HELD.set(file).ok();
            true
        }
        Ok(None) => false,
        Err(e) => {
            crate::log::line(&format!("Could not check for another running Eclipse: {e}"));
            true
        }
    }
}

fn claim(path: &Path) -> io::Result<Option<File>> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_eclipse_holds_the_claim_until_it_ends() {
        let dir = std::env::temp_dir().join(format!("eclipse-instance-{}", std::process::id()));
        let path = dir.join("eclipse.lock");
        let first = claim(&path).unwrap_or_else(|e| panic!("claim: {e}"));
        assert!(first.is_some());
        assert!(matches!(claim(&path), Ok(None)));
        drop(first);
        assert!(matches!(claim(&path), Ok(Some(_))));
        fs::remove_dir_all(&dir).ok();
    }
}
