use super::*;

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

