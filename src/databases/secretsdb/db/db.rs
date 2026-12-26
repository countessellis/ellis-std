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
  pub(super) config:    SecretsDBConfig,
  pub(super) pending:   bool,
  pub(super) last_save: u64,
  pub(super) secrets:   Secrets,
  pub(super) artifacts: Artifacts,
  pub(super) kek:       Option<([u8; 16], Zeroizing<[u8; 32]>)>,
  #[cfg(feature = "cert-auth")]
  pub(super) ca:        CA,
}

impl SecretsDB {
  pub fn init(config: &SecretsDBConfig, requests: Receiver<SubsystemRequest>) -> Result<(),String> {
    log::info!("Initializing vault...");
    let mut db: Self = match Self::load(&config) {
      Ok(db) => db,
      Err(err) => {
        if std::path::Path::new(&config.path).exists() {
          return Err(err);
        }
        if let Some(parent) = Path::new(&config.path).parent() {
          if !parent.as_os_str().is_empty() {
            match fs::create_dir_all(parent) {
              Ok(()) => log::info!("Created directory {} if absent.",parent.display()),
              Err(err) => log::error!("Failed to create directory {}: {}",parent.display(), err),
            }
          }
        }
        log::info!("No existing vault at {}, initializing new vault.",config.path);
        let mut salt = [0u8; SALT_LEN];
        rand_bytes(&mut salt).map_err(|e| format!("Failed to generate salt: {}", e))?;
        let kek = Self::derive_kek(&config.passphrase,&salt)?;
        let mut secrets: Secrets = Default::default();
        secrets.insert(&"_hostname".to_string(),&Secret::new(&"hostname".to_string(),&config.hostname));
        #[cfg_attr(not(feature = "cert-auth"), allow(unused_mut))]
        let mut artifacts: Artifacts = Default::default();
        #[cfg(feature = "cert-auth")]
        let ca: CA = match CA::new(&config.hostname,DEFAULT_KEY_SIZE,DEFAULT_CA_VALID) {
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
        let bier: Self = Self {
          config:    config.clone(),
          pending:   false,
          last_save: Utc::now().timestamp_millis() as u64,
          secrets:   secrets,
          artifacts: artifacts,
          kek:       Some((salt,kek)),
          #[cfg(feature = "cert-auth")]
          ca:        ca,
        };
        bier.save();
        bier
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

  pub fn validate_label(operation: &SecretsDBOperation) -> Result<(),String> {
    let label: String = match operation {
      SecretsDBOperation::InsertArtifact { label, .. } => label.clone(),
      SecretsDBOperation::InsertSecret   { label, .. } => label.clone(),
      SecretsDBOperation::GetArtifact { label } => label.clone(),
      SecretsDBOperation::GetSecret   { label } => label.clone(),
      _ => String::new(),
    };
    if label.starts_with("_") { return Err(format!("Label {} forbidden",label)) } else { Ok(()) }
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

  pub fn delete_secret(&mut self, label: &String) -> Option<()> {
    self.secrets.delete(label)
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

  pub fn delete_artifact(&mut self, label: &String) -> Option<()> {
    self.artifacts.delete(label)
  }

  pub fn ca_cert(&mut self) -> Option<Artifact> {
    self.artifacts.get(&"_ca_cert".to_string())
  }
}
