use file_locking::FileExt;
use std::{
  fs,
  path::Path,
};

///////////// Lock

#[derive(Debug)]
pub struct Lock {
  file_handle: fs::File,
  lock_file:   String,
}

impl Drop for Lock {
  fn drop(&mut self) {
    if let Err(err) = self.file_handle.unlock() {
      log::error!("Failed to unlock file descriptor {}: {}",self.lock_file,err);
    }
    let _ = fs::remove_file(&self.lock_file);
    log::info!("Successfully released write lock {}.", self.lock_file);
  }
}

impl Lock {
  pub fn acquire_write_lock(file: &String) -> Result<Lock,String> {
    let lock_file: String = format!("{}.lock",file);
    Self::acquire_lock(&lock_file)
  }

  pub fn acquire_lock(lock_file: &String) -> Result<Lock,String> {
    if let Some(parent_dir) = Path::new(&lock_file).parent() && !parent_dir.as_os_str().is_empty() {
      if let Err(err) = fs::create_dir_all(parent_dir) {
        log::error!("Failed to create parent directory structure for lock file: {}", err);
        return Err(format!("Failed to create directory structure: {}", err));
      }
    }
    log::info!("Attempting to get file lock at {}, will wait until lock is obtained.",lock_file);
    loop {
      let handle = match fs::OpenOptions::new().read(true).write(true).create(true).open(lock_file) {
        Ok(handle) => handle,
        Err(err) => {
          log::error!("Failed to open lock file at {}: {}", lock_file, err);
          return Err(format!("Failed to open lock file at {}: {}", lock_file, err));
        },
      };
      let mut acquired = false;
      match handle.lock_exclusive() {
        Ok(guard) => {
          if Self::is_same_lock_file(&handle, lock_file) {
            std::mem::forget(guard);
            acquired = true;
          }
          let _ = handle.unlock();
        },
        Err(err) => {
          log::warn!("A system error occurred while waiting for file lock: {}", err);
          return Err(format!("A system error occurred while waiting for file lock: {}", err));
        },
      }
      if acquired {
        log::info!("Successfully acquired exclusive file lock file at: {}", lock_file);
        return Ok(Self { file_handle: handle, lock_file: lock_file.clone() });
      }
    }
  }

  fn is_same_lock_file(handle: &fs::File, lock_file: &str) -> bool {
    #[cfg(unix)]
    {
      use std::os::unix::fs::MetadataExt;
      let fd_ino = match handle.metadata() {
        Ok(meta) => meta.ino(),
        Err(_) => return false,
      };
      let path_ino = match fs::metadata(lock_file) {
        Ok(meta) => meta.ino(),
        Err(_) => return false,
      };
      fd_ino == path_ino
    }
  
    #[cfg(not(unix))]
    {
      fs::metadata(lock_file).is_ok()
    }
  }
}
