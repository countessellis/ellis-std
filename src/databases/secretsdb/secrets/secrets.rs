use crate::collections::HashMap;

use super::*;

///////////// Secrets

#[derive(Debug)]
pub struct Secrets {
  pub secrets: HashMap<String,Secret>,
}

impl Default for Secrets {
  fn default() -> Self {
    Secrets { secrets: HashMap::new() }
  }
}

impl Secrets {
  pub fn insert(&mut self, label: &String, secret: &Secret) -> Option<Secret> {
    self.secrets.insert(label.clone(),secret.clone())
  }

  pub fn get(&mut self, label: &String) -> Option<Secret> {
    self.secrets.get(label).cloned()
  }
}
