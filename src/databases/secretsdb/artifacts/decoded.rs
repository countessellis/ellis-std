use std::fmt;
use openssl::{
  pkey::{PKey,Private},
  x509::X509,
};

use super::*;

///////////// DecodedArtifact

pub enum DecodedArtifact {
  Data(SecretSlice<u8>),
  Text(SecretString),
  X509(SecretBox<X509Secret>),
  Aes(SecretSlice<u8>),
  Rsa(SecretBox<PrivateKeySecret>),
}

impl fmt::Display for DecodedArtifact {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::Data(_) => write!(f,"DATA"),
      Self::Text(_) => write!(f,"TEXT"),
      Self::X509(_) => write!(f,"X509"),
      Self::Aes(_)  => write!(f,"AES KEY"),
      Self::Rsa(_)  => write!(f,"RSA KEY"),
    }
  }
}

impl From<Vec<u8>> for DecodedArtifact { fn from(data: Vec<u8>) -> Self { Self::Data(SecretSlice::from(data)) } }
impl From<&[u8]> for DecodedArtifact { fn from(data: &[u8]) -> Self { Self::Data(SecretSlice::from(data.to_vec())) } }
impl From<String> for DecodedArtifact { fn from(text: String) -> Self { Self::Text(SecretString::from(text)) } }
impl From<&str> for DecodedArtifact { fn from(text: &str) -> Self { Self::Text(SecretString::from(text.to_owned())) } }
impl From<X509> for DecodedArtifact { fn from(cert: X509) -> Self { Self::X509(SecretBox::new(Box::new(X509Secret(cert)))) } }
impl From<PKey<Private>> for DecodedArtifact { fn from(pkey: PKey<Private>) -> Self { Self::Rsa(SecretBox::new(Box::new(PrivateKeySecret(pkey)))) } }

impl DecodedArtifact {
  pub fn aes(key: impl AsRef<[u8]>) -> Self { Self::Aes(SecretSlice::from(key.as_ref().to_vec())) }
  pub fn x509(cert: X509) -> Self { Self::X509(SecretBox::new(Box::new(X509Secret(cert)))) }
  pub fn rsa(pkey: PKey<Private>) -> Self { Self::Rsa(SecretBox::new(Box::new(PrivateKeySecret(pkey)))) }
  pub fn encode(&self) -> Result<Artifact, String> { Artifact::encode(self) }
}
