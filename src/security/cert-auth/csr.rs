use openssl::{
  hash::MessageDigest,
  pkey::{PKey,Private},
  rsa::Rsa,
  stack::Stack,
  x509::extension::SubjectAlternativeName,
  x509::{X509NameBuilder,X509Req,X509ReqBuilder},
};
use std::net::IpAddr;

use crate::security::secrets::*;
use super::*;

///////////// CA

impl CA {
  pub fn generate_csr<S: AsRef<str>>(common_name: &str, sans: &[S], bits: u32) -> Result<(SecretBox<X509ReqSecret>,SecretBox<PrivateKeySecret>),String> {
    let rsa = match Rsa::generate(bits) {
      Ok(rsa) => rsa,
      Err(err) => return Err(format!("Failed to generate RSA key for CSR: {}",err)),
    };

    let pkey = match PKey::from_rsa(rsa) {
      Ok(pkey) => pkey,
      Err(err) => return Err(format!("Failed to wrap key for CSR: {}",err)),
    };

    let csr = match Self::build_csr(common_name,sans,&pkey) {
      Ok(csr) => csr,
      Err(err) => return Err(err),
    };
    Ok((SecretBox::new(Box::new(X509ReqSecret(csr))),SecretBox::new(Box::new(PrivateKeySecret(pkey)))))
  }

  pub fn build_csr<S: AsRef<str>>(common_name: &str, sans: &[S], pkey: &PKey<Private>) -> Result<X509Req,String> {
    let mut name_builder = match X509NameBuilder::new() {
      Ok(builder) => builder,
      Err(err) => return Err(format!("Failed to create X509NameBuilder: {}", err)),
    };
    match name_builder.append_entry_by_text("CN", common_name) {
      Ok(()) => {},
      Err(err) => return Err(format!("Failed to set CSR Common Name: {}", err)),
    }
    let subject_name = name_builder.build();
    let mut req_builder = match X509ReqBuilder::new() {
      Ok(builder) => builder,
      Err(err) => return Err(format!("Failed to create X509ReqBuilder: {}", err)),
    };
    match req_builder.set_version(0) {
      Ok(()) => {},
      Err(err) => return Err(format!("Failed to set CSR version: {}", err)),
    }
    match req_builder.set_subject_name(&subject_name) {
      Ok(()) => {},
      Err(err) => return Err(format!("Failed to set CSR subject name: {}", err)),
    }
    match req_builder.set_pubkey(pkey) {
      Ok(()) => {},
      Err(err) => return Err(format!("Failed to set CSR public key: {}", err)),
    }
    if !sans.is_empty() {
      let mut san_builder = SubjectAlternativeName::new();
      for entry in sans {
        let entry: &str = entry.as_ref();
        match entry.parse::<IpAddr>() {
          Ok(_) => {
            san_builder.ip(entry);
          },
          Err(_) => {
            san_builder.dns(entry);
          },
        }
      }
      let san_ext = match san_builder.build(&req_builder.x509v3_context(None)) {
        Ok(ext) => ext,
        Err(err) => return Err(format!("Failed to build SubjectAlternativeName extension: {}", err)),
      };
      let mut extensions = match Stack::new() {
        Ok(stack) => stack,
        Err(err) => return Err(format!("Failed to allocate X509Extension stack: {}", err)),
      };
      match extensions.push(san_ext) {
        Ok(()) => {},
        Err(err) => return Err(format!("Failed to push SAN extension to stack: {}", err)),
      }
      match req_builder.add_extensions(&extensions) {
        Ok(()) => {},
        Err(err) => return Err(format!("Failed to attach extensions to CSR: {}", err)),
      }
    }
    match req_builder.sign(pkey, MessageDigest::sha256()) {
      Ok(()) => {},
      Err(err) => return Err(format!("Failed to sign CSR: {}", err)),
    }
    Ok(req_builder.build())
  }
}
