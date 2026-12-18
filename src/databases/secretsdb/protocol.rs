use std::{
  fmt,
};

pub use crate::protocol::*;

///////////// SecretsDBOperation

#[derive(Debug, Clone)]
pub enum SecretsDBOperation {
  Exit,
  None,
}

impl fmt::Display for SecretsDBOperation {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::Exit => write!(f,"exit"),
      Self::None => write!(f,"none"),
    }
  }
}
