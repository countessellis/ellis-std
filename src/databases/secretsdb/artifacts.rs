use openssl::{
  pkey::{PKey,Private},
  x509::X509,
};
use std::{
  ops::Deref,
};

use crate::collections::HashMap;

use super::*;

///////////// ArtifactFormat

#[derive(Debug, Clone)]
pub enum ArtifactFormat {
  Data,
  Text,
  X509,
  Aes,
  Rsa,
}

impl TryFrom<u16> for ArtifactFormat {
  type Error = ();
  fn try_from(value: u16) -> Result<Self, Self::Error> {
    match value {
      1  => Ok(Self::Data),
      2  => Ok(Self::Text),
      3  => Ok(Self::X509),
      4  => Ok(Self::Aes),
      5  => Ok(Self::Rsa),
      _  => Ok(Self::Data),
    }
  }
}

impl ArtifactFormat {
  pub fn encode(&self) -> u16 {
    match self {
      Self::Data => 1,
      Self::Text => 2,
      Self::X509 => 3,
      Self::Aes  => 4,
      Self::Rsa  => 5,
    }
  }
}

///////////// Artifact

#[derive(Debug)]
pub struct Artifact {
  pub format:   ArtifactFormat,
  pub artifact: SecretSlice<u8>,
}

impl Clone for Artifact {
  fn clone(&self) -> Self {
    Self {
      format: self.format.clone(),
      artifact: SecretSlice::from(self.artifact.expose_secret().to_vec()),
    }
  }
}

impl Artifact {
  pub fn decode(&self) -> Result<DecodedArtifact,String> {
    let raw = self.artifact.expose_secret();
    match self.format {
      ArtifactFormat::Data => Ok(DecodedArtifact::Data(self.artifact.clone())),
      ArtifactFormat::Text => {
        let text = std::str::from_utf8(raw).map_err(|err| format!("Invalid UTF-8 in Text artifact: {}",err))?;
        Ok(DecodedArtifact::Text(SecretString::from(text.to_owned())))
      },
      ArtifactFormat::X509 => {
        let cert = X509::from_pem(raw).or_else(|_| X509::from_der(raw)).map_err(|err| format!("Failed to parse X509 artifact: {}",err))?;
        Ok(DecodedArtifact::X509(SecretBox::new(Box::new(X509Secret(cert)))))
      },
      ArtifactFormat::Aes => match raw.len() {
        16|24|32 => Ok(DecodedArtifact::Aes(SecretSlice::from(raw.to_vec()))),
        len => Err(format!("Invalid AES key length: expected 16, 24, or 32 bytes, got {}",len)),
      },
      ArtifactFormat::Rsa => {
        let pkey = PKey::private_key_from_pem(raw).or_else(|_| PKey::private_key_from_pem(raw)).map_err(|err| format!("Failed to parse RSA private key: {}",err))?;
        Ok(DecodedArtifact::Rsa(SecretBox::new(Box::new(PrivateKeySecret(pkey)))))
      }
    }
  }

  pub fn encode(decoded: &DecodedArtifact) -> Result<Self, String> {
    match decoded {
      DecodedArtifact::Data(data) => Ok(Self { format: ArtifactFormat::Data, artifact: SecretSlice::from(data.expose_secret().to_vec()) }),
      DecodedArtifact::Text(text) => Ok(Self { format: ArtifactFormat::Text, artifact: SecretSlice::from(text.expose_secret().as_bytes().to_vec()) }),
      DecodedArtifact::X509(cert) => {
        let pem = Zeroizing::new(
          cert.expose_secret().to_pem().map_err(|e| format!("Failed to encode X509 certificate to PEM: {e}"))?
        );
        Ok(Self { format: ArtifactFormat::X509, artifact: SecretSlice::from(pem.to_vec()) })
      },
      DecodedArtifact::Aes(key) => {
        let raw = key.expose_secret();
        match raw.len() {
          16 | 24 | 32 => Ok(Self { format: ArtifactFormat::Aes, artifact: SecretSlice::from(raw.to_vec()) }),
          len => Err(format!("Invalid AES key length: expected 16, 24, or 32 bytes, got {}",len)),
        }
      },
      DecodedArtifact::Rsa(pkey) => {
        let pem = Zeroizing::new(
          pkey.expose_secret().private_key_to_pem_pkcs8().map_err(|e| format!("Failed to encode RSA private key to PEM: {e}"))?,
        );
        Ok(Self { format: ArtifactFormat::Rsa, artifact: SecretSlice::from(pem.to_vec()) })
      }
    }
  }
}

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

///////////// Artifacts

#[derive(Debug, Clone)]
pub struct Artifacts {
  pub(super) artifacts: HashMap<String,Artifact>,
}

impl Default for Artifacts {
  fn default() -> Self {
    Artifacts { artifacts: HashMap::new() }
  }
}

impl Artifacts {
  pub(super) fn insert(&mut self, label: &String, artifact: &Artifact) -> Option<Artifact> {
    self.artifacts.insert(label.clone(),artifact.clone())
  }

  pub(super) fn get(&mut self, label: &String) -> Option<Artifact> {
    self.artifacts.get(label).cloned()
  }
}

