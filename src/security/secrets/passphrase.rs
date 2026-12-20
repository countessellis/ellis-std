use std::io::ErrorKind;

use super::*;

///////////// PassphraseSecret

#[derive(Debug)]
pub struct PassphraseSecret(SecretString);

impl Clone for PassphraseSecret {
  fn clone(&self) -> Self {
    Self(SecretString::from(self.0.expose_secret()))
  }
}

impl PassphraseSecret {
  pub fn prompt(message: &str) -> Result<Self, String> {
    match prompt_password(message) {
      Ok(raw) => Ok(Self(SecretString::from(raw))),
      Err(err) => {
        let reason = match err.kind() {
          ErrorKind::UnexpectedEof => "Prompt cancelled.",
          ErrorKind::Interrupted => "Prompt interrupted.",
          ErrorKind::PermissionDenied => "Permission denied accessing terminal.",
          ErrorKind::NotFound | ErrorKind::Unsupported => "No interactive terminal (TTY) available.",
          _ => "Unable to read from terminal.",
        };
        log::error!("Passphrase Prompt: {} ({})", reason, err);
        Err(reason.to_string())
      }
    }
  }

  pub fn new(raw: impl Into<SecretString>) -> Self { Self(raw.into()) }
  pub fn expose(&self) -> &str { self.0.expose_secret() }
  pub fn as_bytes(&self) -> &[u8] { self.0.expose_secret().as_bytes() }
  pub fn is_empty(&self) -> bool { self.0.expose_secret().is_empty() }
}
