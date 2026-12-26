use std::{
  fmt,
};

pub use crate::{
  collections::Config,
};
#[cfg(feature = "cert-auth")]
pub use crate::security::cert_auth::CertProfile;

pub use super::*;

///////////// SecretsDBOperation

#[derive(Debug, Clone)]
pub enum SecretsDBOperation {
  InsertArtifact { label: String, artifact: Artifact},
  InsertSecret   { label: String, secret:   Secret },
  GetArtifact    { label: String },
  GetSecret      { label: String },
  DeleteArtifact { label: String },
  DeleteSecret   { label: String },
  ListArtifacts,
  ListSecrets,
  #[cfg(feature = "cert-auth")]
  SignCert       { csr: SecretBox<X509ReqSecret>, profile: CertProfile, valid_days: u32 },
  #[cfg(feature = "cert-auth")]
  CACert,
  Exit,
  None,
}

impl fmt::Display for SecretsDBOperation {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::InsertArtifact { label, .. } => write!(f,"insert artifact '{}'",label),
      Self::InsertSecret   { label, .. } => write!(f,"insert secret '{}'",label),
      Self::GetArtifact    { label, .. } => write!(f,"get artifact '{}'",label),
      Self::GetSecret      { label, .. } => write!(f,"get secret '{}'",label),
      Self::DeleteArtifact { label, .. } => write!(f,"delete artifact '{}'",label),
      Self::DeleteSecret   { label, .. } => write!(f,"delete secret '{}'",label),
      Self::ListArtifacts                => write!(f,"list artifacts"),
      Self::ListSecrets                  => write!(f,"list secrets"),
      #[cfg(feature = "cert-auth")]
      Self::SignCert       { .. }        => write!(f,"sign cert"),
      Self::CACert                       => write!(f,"get CA cert"),
      Self::Exit                         => write!(f,"exit"),
      Self::None                         => write!(f,"none"),
    }
  }
}
