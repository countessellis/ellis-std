use super::*;

///////////// SecretsDBConfig

#[derive(Clone,Debug)]
pub struct SecretsDBConfig {
  pub path:       String,
  pub hostname:   String,
  pub passphrase: PassphraseSecret,
}

