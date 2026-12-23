use openssl::{
  pkey::{PKey,Private},
};
use std::{
  ops::Deref,
};

use super::*;

///////////// PrivateKeySecret

#[derive(Debug)]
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
