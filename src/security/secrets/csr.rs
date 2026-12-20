use openssl::{
  x509::X509Req,
};
use std::{
  ops::Deref,
};

use super::*;

///////////// X509ReqSecret

pub struct X509ReqSecret(pub X509Req);

impl Deref for X509ReqSecret {
  type Target = X509Req;
  fn deref(&self) -> &Self::Target { &self.0 }
}

impl CloneableSecret for X509ReqSecret {}

impl Clone for X509ReqSecret {
  fn clone(&self) -> Self {
    let der = match self.0.to_der() {
      Ok(der) => der,
      Err(err) => panic!("Failed to serialize X509Req to DER during clone: {}", err),
    };
    let req = match X509Req::from_der(&der) {
      Ok(req) => req,
      Err(err) => panic!("Failed to deserialize X509Req from DER during clone: {}", err),
    };
    Self(req)
  }
}

impl Zeroize for X509ReqSecret {
  fn zeroize(&mut self) {}
}

