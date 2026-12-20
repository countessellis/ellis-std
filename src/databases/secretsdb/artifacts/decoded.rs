use openssl::{
  pkey::{PKey,Private},
  x509::X509,
};
use std::{
  ops::Deref,
};

use super::*;

///////////// DecodedArtifact

pub struct PrivateKeySecret(pub PKey<Private>);

impl Deref for PrivateKeySecret {
  type Target = PKey<Private>;
  fn deref(&self) -> &Self::Target { &self.0 }
}

impl Zeroize for PrivateKeySecret {
  fn zeroize(&mut self) {}
}

pub struct X509Secret(pub X509);

impl Deref for X509Secret {
  type Target = X509;
  fn deref(&self) -> &Self::Target { &self.0 }
}

impl Zeroize for X509Secret {
  fn zeroize(&mut self) {}
}

pub enum DecodedArtifact {
  Data(SecretSlice<u8>),
  Text(SecretString),
  X509(SecretBox<X509Secret>),
  Aes(SecretSlice<u8>),
  Rsa(SecretBox<PrivateKeySecret>),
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
