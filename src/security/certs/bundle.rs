use openssl::{
  error::ErrorStack,
  ssl::SslContextBuilder,
};

use crate::security::secrets::{PrivateKeySecret,X509Secret};

///////////// TlsCertBundle

#[derive(Clone,Debug)]
pub struct TlsCertBundle {
  pub cert:  X509Secret,
  pub chain: Vec<X509Secret>,
  pub key:   PrivateKeySecret,
}

impl TlsCertBundle {
  pub fn bundle(cert: &X509Secret, chain: &Vec<X509Secret>, key: &PrivateKeySecret) -> Self {
    Self {
      cert:  cert.clone(),
      chain: chain.clone(),
      key:   key.clone(),
    }
  }

  pub fn update_cert(&mut self, cert: &X509Secret) -> X509Secret {
    std::mem::replace(&mut self.cert,cert.clone())
  }

  pub fn update_key(&mut self, key: &PrivateKeySecret) -> PrivateKeySecret {
    std::mem::replace(&mut self.key,key.clone())
  }

  pub fn append_chain(&mut self, cert: &X509Secret) -> usize {
    self.chain.push(cert.clone());
    self.chain.len()
  }

  pub fn clear_chain(&mut self) {
    let _ = std::mem::take(&mut self.chain);
  }

  pub fn apply_secret_bundle(builder: &mut SslContextBuilder, bundle: &TlsCertBundle) -> Result<(), ErrorStack> {
    builder.set_certificate(&bundle.cert)?;
    for intermediate in &bundle.chain {
      builder.add_extra_chain_cert(intermediate.0.clone())?;
    }
    builder.set_private_key(&bundle.key)?;
    builder.check_private_key()
  }
}

