//! Each window leases a unique local snapshot. OS locks expire on process exit.
use crate::Project;
use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn directory() -> io::Result<PathBuf> {
    let root = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("XDG_DATA_HOME").map(PathBuf::from))
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
    };
    root.filter(|p| p.is_absolute())
        .map(|p| p.join("OxyPaint/recovery"))
        .ok_or_else(|| io::Error::other("No local recovery directory"))
}

pub struct Recovery {
    path: PathBuf,
    lock: Option<File>,
}
impl Recovery {
    pub fn start(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = dir.join(format!("session-{time}-{}.oxy", std::process::id()));
        let lock = File::create_new(path.with_extension("lock"))?;
        lock.try_lock()?;
        Ok(Self {
            path,
            lock: Some(lock),
        })
    }
    pub fn interrupted(dir: &Path) -> io::Result<Vec<Self>> {
        let mut found = vec![];
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file()
                || !entry.file_name().to_string_lossy().starts_with("session-")
                || path.extension().is_none_or(|e| e != "oxy")
            {
                continue;
            }
            let lock = File::options()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(path.with_extension("lock"))?;
            match lock.try_lock() {
                Ok(()) => found.push(Self {
                    path,
                    lock: Some(lock),
                }),
                Err(fs::TryLockError::WouldBlock) => continue,
                Err(fs::TryLockError::Error(e)) => return Err(e),
            }
        }
        found.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(found)
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn write(&self, doc: &Project) -> Result<(), String> {
        // A crash can leave an incomplete temp file. Never reuse or remove a
        // pre-existing file. Only our own temp may replace this session's copy.
        let temp = self
            .path
            .with_extension(format!("{}.tmp", std::process::id()));
        let bytes = doc.encode()?;
        let mut options = File::options();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temp).map_err(|e| e.to_string())?;
        let write = || -> io::Result<()> {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &self.path)
        };
        write().map_err(|e| {
            let _ = fs::remove_file(temp);
            e.to_string()
        })
    }
    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_file(&self.path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}
impl Drop for Recovery {
    fn drop(&mut self) {
        self.lock.take();
        if !self.path.exists() {
            let _ = fs::remove_file(self.path.with_extension("lock"));
        }
    }
}
