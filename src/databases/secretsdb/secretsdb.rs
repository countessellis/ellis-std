use chrono::Utc;
use crossbeam_channel::Receiver;
use openssl::rand::rand_bytes;
use std::{
  fs,
  path::Path,
  thread,
};
use zeroize::Zeroizing;

use super::defaults::*;
use super::protocol::*;

///////////// SecretsDB

pub struct SecretsDB {
  pub(super) path:      String,
  pub(super) pending:   bool,
  pub(super) last_save: u64,
  pub(super) secrets:   Secrets,
  pub(super) artifacts: Artifacts,
  pub(super) kek:       Option<([u8; 16], Zeroizing<[u8; 32]>)>,
}

impl SecretsDB {
  pub fn init(path: &String, passphrase: &String, requests: Receiver<SubsystemRequest>) -> Result<(),String> {
    log::info!("Initializing vault...");
    let mut db: Self = match Self::load(path,passphrase) {
      Ok(db) => db,
      Err(err) => {
        if std::path::Path::new(path).exists() {
          return Err(err);
        }
        if let Some(parent) = Path::new(&path).parent() {
          if !parent.as_os_str().is_empty() {
            match fs::create_dir_all(parent) {
              Ok(()) => log::info!("Created directory {} if absent.", parent.display()),
              Err(err) => log::error!("Failed to create directory {}: {}", parent.display(), err),
            }
          }
        }
        log::info!("No existing vault at {}, initializing new vault.", path);
        let mut salt = [0u8; SALT_LEN];
        rand_bytes(&mut salt).map_err(|e| format!("Failed to generate salt: {}", e))?;
        let kek = Self::derive_kek(passphrase,&salt)?;
        Self {
          path:      path.clone(),
          pending:   false,
          last_save: Utc::now().timestamp_millis() as u64,
          secrets:   Default::default(),
          artifacts: Default::default(),
          kek:       Some((salt,kek)),
        }
      },
    };
    thread::spawn({
      let requests = requests.clone();
      move || {
        db.engine(requests);
      }
    });
    log::info!("Successfully initialized vault.");
    Ok(())
  }

  pub fn insert_secret(&mut self, label: &String, secret: &Secret) -> Option<Secret> {
    log::debug!("Inserting new secret labeled '{}'",label);
    let old: Option<Secret> = self.secrets.insert(label,secret);
    self.pending = true;
    old
  }

  pub fn get_secret(&mut self, label: &String) -> Option<Secret> {
    self.secrets.get(label)
  }

  pub fn insert_artifact(&mut self, label: &String, format: &ArtifactFormat, artifact: &Vec<u8>) -> Option<Artifact> {
    log::debug!("Inserting new artifact labeled '{}'",label);
    let old: Option<Artifact> = self.artifacts.insert(label,format,artifact);
    self.pending = true;
    old
  }

  pub fn get_artifact(&mut self, label: &String) -> Option<Artifact> {
    self.artifacts.get(label)
  }
}
