use openssl::{
  x509::X509,
};
use std::{
  ops::Deref,
};

use super::*;

///////////// X509Secret

#[derive(Debug)]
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

