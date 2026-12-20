use chrono::Utc;
use crossbeam_channel::Receiver;
use openssl::rand::rand_bytes;
use std::{
  fs,
  path::Path,
  thread,
};
use zeroize::Zeroizing;

use super::*;

///////////// SecretsDB

pub struct SecretsDB {
  pub(super) path:      String,
  pub(super) pending:   bool,
  pub(super) last_save: u64,
  pub(super) secrets:   Secrets,
  pub(super) artifacts: Artifacts,
  pub(super) kek:       Option<([u8; 16], Zeroizing<[u8; 32]>)>,
  #[cfg(feature = "cert-auth")]
  pub(super) ca:        CA,
}

impl SecretsDB {
  pub fn init(path: &String, hostname: &String, passphrase: &String, requests: Receiver<SubsystemRequest>) -> Result<(),String> {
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
        let mut secrets: Secrets = Default::default();
        secrets.insert(&"_hostname".to_string(),&Secret::new(&"hostname".to_string(),&hostname));
        #[cfg_attr(not(feature = "cert-auth"), allow(unused_mut))]
        let mut artifacts: Artifacts = Default::default();
        let pending: bool = false;
        #[cfg(feature = "cert-auth")]
        let ca: CA = match CA::new(&hostname,DEFAULT_KEY_SIZE,DEFAULT_CA_VALID) {
          Ok(ca) => {
            let (cert,key) = ca.to_decoded_artifacts();
            match cert.encode() {
              Ok(cert) => { let _ = artifacts.insert(&"_ca_cert".to_string(),&cert); },
              Err(err) => return Err(format!("Failed to encode cert: {}",err)),
            }
            match key.encode() {
              Ok(key) => { let _ = artifacts.insert(&"_ca_key".to_string(),&key); },
              Err(err) => return Err(format!("Failed to encode key: {}",err)),
            }
            ca
          },
          Err(err) => return Err(format!("Failed to initialize CA: {}",err)),
        };
        Self {
          path:      path.clone(),
          pending:   pending,
          last_save: Utc::now().timestamp_millis() as u64,
          secrets:   secrets,
          artifacts: artifacts,
          kek:       Some((salt,kek)),
          #[cfg(feature = "cert-auth")]
          ca:        ca,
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

  pub fn insert_artifact(&mut self, label: &String, artifact: &Artifact) -> Option<Artifact> {
    log::debug!("Inserting new artifact labeled '{}'",label);
    let old: Option<Artifact> = self.artifacts.insert(label,artifact);
    self.pending = true;
    old
  }

  pub fn get_artifact(&mut self, label: &String) -> Option<Artifact> {
    self.artifacts.get(label)
  }
}
