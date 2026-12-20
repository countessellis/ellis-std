///////////// CertProfile

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertProfile {
  Server,
  Client,
}

impl CertProfile {
  pub fn from_str(input: &str) -> Result<Self,String> {
    match input.trim().to_ascii_lowercase().as_str() {
      "server" => Ok(Self::Server),
      "client" => Ok(Self::Client),
      _      => Err(format!("Unsupported certificate profile '{}': expected server or client.",input)),
    }
  }
}

