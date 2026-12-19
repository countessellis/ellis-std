use secrecy::{ExposeSecret,SecretString};

use crate::collections::HashMap;

///////////// Secret

#[derive(Debug)]
pub struct Secret {
  pub key:   String,
  pub value: SecretString,
}

impl Clone for Secret {
  fn clone(&self) -> Self {
    Self {
      key: self.key.clone(),
      value: SecretString::from(self.value.expose_secret()),
    }
  }
}

impl Secret {
  pub fn new(key: &String, value: &String) -> Secret {
    Secret { key: key.clone(), value: SecretString::from(value.clone()) }
  }
}

///////////// Secrets

#[derive(Debug)]
pub struct Secrets {
  pub(super) secrets: HashMap<String,Secret>,
}

impl Default for Secrets {
  fn default() -> Self {
    Secrets { secrets: HashMap::new() }
  }
}

impl Secrets {
  pub(super) fn insert(&mut self, label: &String, secret: &Secret) -> Option<Secret> {
    self.secrets.insert(label.clone(),secret.clone())
  }

  pub(super) fn get(&mut self, label: &String) -> Option<Secret> {
    self.secrets.get(label).cloned()
  }
}
