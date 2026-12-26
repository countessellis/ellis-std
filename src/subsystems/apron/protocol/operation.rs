use std::fmt;

use super::*;

///////////// ApronOperation

#[derive(Debug,Clone)]
pub enum ApronOperation {
  ServerInfo,
  SendCommand { id: Option<ApronId>, from: ApronUser, command: ApronMessage },
  SendMessage { id: Option<ApronId>, from: ApronUser, message: ApronMessage },
  GetLast,
  Auth        { id: Option<ApronId>, auth: ApronFrame },
  UpdateMe    { id: Option<ApronId>, me: ApronUser },
  History     { id: Option<ApronId>, history: ApronFrame },
  Poll        { last: ApronId, me: ApronUser },
  Exit,
  None,
}

impl fmt::Display for ApronOperation {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::ServerInfo         => write!(f,"server info"),
      Self::SendCommand { .. } => write!(f,"send command"),
      Self::SendMessage { .. } => write!(f,"send message"),
      Self::GetLast            => write!(f,"get last sequence"),
      Self::Auth        { .. } => write!(f,"authenticate"),
      Self::UpdateMe    { .. } => write!(f,"update me"),
      Self::History     { .. } => write!(f,"get history"),
      Self::Poll        { .. } => write!(f,"poll for new notifications"),
      Self::Exit               => write!(f,"exit"),
      Self::None               => write!(f,"none"),
    }
  }
}

