use std::{
  fmt,
};

pub use crate::{
  collections::Config,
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
