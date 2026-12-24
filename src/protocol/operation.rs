use std::fmt;

///////////// SubsystemOperation

#[derive(Debug,Clone)]
pub enum SubsystemOperation {
  Exit,
  None,
}

impl fmt::Display for SubsystemOperation {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::Exit               => write!(f,"exit"),
      Self::None               => write!(f,"none"),
    }
  }
}

