use openssl::{
  pkey::{PKey},
  x509::X509,
};
use std::{
  fmt,
  fs,
  path::Path,
};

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

impl fmt::Display for ArtifactFormat {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::Data => write!(f,"DATA"),
      Self::Text => write!(f,"TEXT"),
      Self::X509 => write!(f,"X509"),
      Self::Aes  => write!(f,"AES KEY"),
      Self::Rsa  => write!(f,"RSA KEY"),
    }
  }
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

  pub fn from_str(input: &str) -> Result<Self,String> {
    match input.trim().to_ascii_lowercase().as_str() {
      "data" => Ok(Self::Data),
      "text" => Ok(Self::Text),
      "x509" => Ok(Self::X509),
      "aes"  => Ok(Self::Aes),
      "rsa"  => Ok(Self::Rsa),
      _      => Err(format!("Unknown artifact format '{}': expected data, text, x509, aes, or rsa",input)),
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

  pub fn to_file(&self, path: &String) -> Result<(), String> {
    let file_path = Path::new(path);
    if let Some(parent) = file_path.parent() && !parent.as_os_str().is_empty() {
      match fs::create_dir_all(parent) {
        Ok(())   => {},
        Err(err) => return Err(format!("Failed to create directory {}: {}",parent.display(),err)),
      }
    }
    match fs::write(file_path,self.artifact.expose_secret()) {
      Ok(()) => Ok(()),
      Err(err) => Err(format!("Failed to write artifact to {}: {}", path, err)),
    }
  }

  pub fn from_file(path: &str, format: &ArtifactFormat) -> Result<Self, String> {
    let raw = match fs::read(path) {
      Ok(raw) => raw,
      Err(err) => return Err(format!("Failed to read artifact from {}: {}",path,err)),
    };
    Ok(Self {
      format:   format.clone(),
      artifact: SecretSlice::from(raw),
    })
  }
}
