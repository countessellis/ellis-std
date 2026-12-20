use super::defaults::*;

///////////// BierHeader

#[derive(Debug, Clone, Copy)]
pub(crate) struct BierHeader {
  pub(crate) magic: [u8; 4],
  pub(crate) version: u16,
}

impl BierHeader {
  pub(crate) fn new() -> Self {
    Self {
      magic: BIER_MAGIC,
      version: BIER_VERSION,
    }
  }

  pub(crate) fn to_bytes(&self) -> [u8; BIER_HEADER_LEN] {
    let mut buf = [0u8; BIER_HEADER_LEN];
    buf[..4].copy_from_slice(&self.magic);
    buf[4..6].copy_from_slice(&self.version.to_be_bytes());
    buf
  }

  pub(crate) fn from_bytes(buf: &[u8; BIER_HEADER_LEN]) -> Result<Self, String> {
    let magic: [u8; 4] = buf[..4].try_into().unwrap();
    if magic != BIER_MAGIC { return Err("Invalid vault file: bad magic bytes".to_string()); }
    let version = u16::from_be_bytes([buf[4], buf[5]]);
    if version != BIER_VERSION { return Err(format!("Unsupported vault version: {}", version)); }
    Ok(Self { magic, version })
  }
}

