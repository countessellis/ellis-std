use crate::collections::HashMap;

///////////// Secret

#[derive(Debug, Clone)]
pub struct Secret {
  pub key:   String,
  pub value: String,
}

///////////// Secrets

#[derive(Debug, Clone)]
pub struct Secrets {
  pub(super) secrets: HashMap<String,Secret>,
}

impl Default for Secrets {
  fn default() -> Self {
    Secrets { secrets: HashMap::new() }
  }
}

impl Secrets {
  pub(super) fn insert(&mut self, label: &String, key: &String, value: &String) -> Option<Secret> {
    let secret: Secret = Secret { key: key.clone(), value: value.clone() };
    self.secrets.insert(label.clone(),secret)
  }

  pub(super) fn get(&mut self, label: &String) -> Option<Secret> {
    self.secrets.get(label).cloned()
  }
}
