use zeroize::Zeroizing;

use super::*;

///////////// SecretsDB

pub struct SecretsDB {
  pub(super) path:      String,
  pub(super) secrets:   Secrets,
  pub(super) artifacts: Artifacts,
  pub(super) kek:       Option<([u8; 16], Zeroizing<[u8; 32]>)>,
}

impl SecretsDB {
  pub fn new(path: &String, passphrase: &String) -> Result<Self,String> {
    log::info!("Initializing vault...");
    log::info!("Successfully initialized vault.");
    match Self::load(path,passphrase) {
      Ok(db)   => Ok(db),
      Err(err) => Err(err),
    }
  }

  pub fn insert_secret(&mut self, label: &String, key: &String, value: &String) -> Option<Secret> {
    self.secrets.insert(label,key,value)
  }

  pub fn get_secret(&mut self, label: &String) -> Option<Secret> {
    self.secrets.get(label)
  }

  pub fn insert_artifact(&mut self, label: &String, format: &ArtifactFormat, artifact: &Vec<u8>) -> Option<Artifact> {
    self.artifacts.insert(label,format,artifact)
  }

  pub fn get_artifact(&mut self, label: &String) -> Option<Artifact> {
    self.artifacts.get(label)
  }
}
