use std::{
  fmt,
};

pub use crate::protocol::*;

pub use super::*;

///////////// SecretsDBOperation

#[derive(Debug, Clone)]
pub enum SecretsDBOperation {
  InsertSecret { label: String, secret: Secret },
  Exit,
  None,
}

impl fmt::Display for SecretsDBOperation {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::InsertSecret { label, .. } => write!(f,"insert secret '{}'",label),
      Self::Exit                       => write!(f,"exit"),
      Self::None                       => write!(f,"none"),
    }
  }
}
