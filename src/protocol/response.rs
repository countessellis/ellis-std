use std::{
  fmt,
};

use crate::collections::Config;

///////////// SubsystemResponse

#[derive(Debug, Clone)]
pub enum SubsystemResponse {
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

impl fmt::Display for SubsystemResponse {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::Bytes       { .. }        => write!(f,"raw bytes"),
      Self::Config      { .. }        => write!(f,"config"),
      Self::Id          { .. }        => write!(f,"ID"),
      Self::Ids         { .. }        => write!(f,"set of IDs"),
      Self::Text        { .. }        => write!(f,"text"),
      Self::Error       { .. }        => write!(f,"error"),
      Self::Ok                        => write!(f,"ok"),
      Self::Exit                      => write!(f,"exit"),
      Self::None                      => write!(f,"none"),
    }
  }
}

