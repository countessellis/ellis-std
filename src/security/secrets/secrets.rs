use openssl::{
  pkey::{PKey,Private},
  x509::X509,
};
use std::{
  ops::Deref,
};

use super::*;

///////////// PrivateKeySecret

pub struct PrivateKeySecret(pub PKey<Private>);

impl Deref for PrivateKeySecret {
  type Target = PKey<Private>;
  fn deref(&self) -> &Self::Target { &self.0 }
}

impl CloneableSecret for PrivateKeySecret {}

impl Clone for PrivateKeySecret {
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}

impl Zeroize for PrivateKeySecret {
  fn zeroize(&mut self) {}
}

///////////// X509Secret

pub struct X509Secret(pub X509);

impl Deref for X509Secret {
  type Target = X509;
  fn deref(&self) -> &Self::Target { &self.0 }
}

impl CloneableSecret for X509Secret {}

impl Clone for X509Secret {
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}

impl Zeroize for X509Secret {
  fn zeroize(&mut self) {}
}

