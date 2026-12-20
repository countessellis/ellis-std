use std::{
  fmt,
};

pub use crate::{
  collections::Config,
  protocol::*,
};

pub use super::*;

///////////// SecretsDBOperation

#[derive(Debug, Clone)]
pub enum SecretsDBOperation {
  InsertArtifact { label: String, artifact: Artifact},
  InsertSecret   { label: String, secret:   Secret },
  GetArtifact { label: String },
  GetSecret   { label: String },
  Exit,
  None,
}

impl fmt::Display for SecretsDBOperation {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::InsertArtifact { label, .. } => write!(f,"insert artifact '{}'",label),
      Self::InsertSecret   { label, .. } => write!(f,"insert secret '{}'",label),
      Self::GetArtifact    { label, .. } => write!(f,"get artifact '{}'",label),
      Self::GetSecret      { label, .. } => write!(f,"get secret '{}'",label),
      Self::Exit                         => write!(f,"exit"),
      Self::None                         => write!(f,"none"),
    }
  }
}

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

