use openssl::{
  pkey::PKey,
  rsa::Rsa,
};

use crate::security::secrets::*;

#[cfg(feature = "secretsdb")]
use crate::databases::secretsdb::DecodedArtifact;

///////////// CA

pub struct CA {
  pub(super) cert: SecretBox<X509Secret>,
  pub(super) key:  SecretBox<PrivateKeySecret>,
}

impl CA {
  pub fn new(common_name: &String, key_size: u32, valid_days: u32) -> Result<Self, String> {
    log::info!("Initializing new Certificate Authority for {}...", common_name);
    let rsa = Rsa::generate(key_size).map_err(|err| format!("Failed to generate CA RSA key: {}", err))?;
    let pkey = PKey::from_rsa(rsa).map_err(|err| format!("Failed to wrap CA RSA key: {}", err))?;
    let cert = Self::build_ca_cert(&pkey, common_name, valid_days)?;
    log::info!("Successfully initialized new certificate authority.");
    Ok(Self {
      cert: SecretBox::new(Box::new(X509Secret(cert))),
      key:  SecretBox::new(Box::new(PrivateKeySecret(pkey))),
    })
  }

  pub fn from_secrets(cert: Option<SecretBox<X509Secret>>,key: Option<SecretBox<PrivateKeySecret>>) -> Result<Self,String> {
    let cert = cert.ok_or_else(|| "Missing CA certificate".to_string())?;
    let key = key.ok_or_else(|| "Missing CA private key".to_string())?;
    let pub_key = cert.expose_secret().public_key().map_err(|err| format!("Failed to extract public key from CA cert: {}", err))?;
    if !pub_key.public_eq(key.expose_secret()) { return Err("CA certificate does not match the provided private key".to_string()); }
    log::info!("Successfully restored certificate authority from existing secrets.");
    Ok(Self { cert: cert, key: key })
  }

  pub fn cert(&self) -> &SecretBox<X509Secret>       { &self.cert }
  pub fn key(&self)  -> &SecretBox<PrivateKeySecret> { &self.key }

  #[cfg(feature = "secretsdb")]
  pub fn to_decoded_artifacts(&self) -> (DecodedArtifact, DecodedArtifact) {
    (DecodedArtifact::X509(self.cert.clone()),DecodedArtifact::Rsa(self.key.clone()))
  }
}
