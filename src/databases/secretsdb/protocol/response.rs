pub use crate::collections::Config;

pub use super::*;

///////////// SecretsBResponse

#[derive(Debug,Clone)]
pub enum SecretsDBResponse {
  Secret(Secret),
  Artifact(Artifact),
  Bytes(Vec<u8>),
  Config(Config),
  Id(u64),
  Ids(Vec<u64>),
  Text(String),
  Error(String),
  Exit,
  None,
  Ok,
}

