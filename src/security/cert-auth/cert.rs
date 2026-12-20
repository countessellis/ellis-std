use openssl::{
  asn1::{Asn1Integer,Asn1Time},
  bn::{BigNum,MsbOption},
  hash::MessageDigest,
  pkey::{PKey,Private},
  x509::extension::{AuthorityKeyIdentifier,BasicConstraints,ExtendedKeyUsage,KeyUsage,SubjectKeyIdentifier},
  x509::{X509Builder,X509NameBuilder,X509Req,X509},
};

use super::*;

use crate::security::secrets::*;

///////////// CA

impl CA {
  pub fn build_ca_cert(pkey: &PKey<Private>,common_name: &String,valid_days: u32) -> Result<X509, String> {
    let mut name_builder = X509NameBuilder::new().map_err(|err| format!("Failed to create X509NameBuilder: {}",err))?;
    name_builder.append_entry_by_text("CN", common_name.as_str()).map_err(|err| format!("Failed to set CA CN: {}",err))?;
    let name = name_builder.build();
    let mut builder = X509Builder::new().map_err(|err| format!("Failed to create X509Builder: {}",err))?;
    builder.set_version(2).map_err(|err| format!("Failed to set X509 version: {}",err))?;
    let serial = Self::random_serial()?;
    builder.set_serial_number(&serial).map_err(|err| format!("Failed to set serial: {}",err))?;
    builder.set_subject_name(&name).map_err(|err| format!("Failed to set subject: {}",err))?;
    builder.set_issuer_name(&name).map_err(|err| format!("Failed to set issuer: {}",err))?;
    builder.set_pubkey(pkey).map_err(|err| format!("Failed to set CA pubkey: {}",err))?;
    let not_before = Asn1Time::days_from_now(0).map_err(|err| format!("Failed to create not_before time: {}",err))?;
    let not_after = Asn1Time::days_from_now(valid_days).map_err(|err| format!("Failed to create not_after time: {}",err))?;
    builder.set_not_before(&not_before).map_err(|err| format!("Failed to set not_before: {}",err))?;
    builder.set_not_after(&not_after).map_err(|err| format!("Failed to set not_after: {}",err))?;
    let basic_constraints = BasicConstraints::new().critical().ca().build().map_err(|err| format!("Failed to build BasicConstraints: {}",err))?;
    builder.append_extension(basic_constraints).map_err(|err| format!("Failed to add BasicConstraints: {}",err))?;
    let key_usage = KeyUsage::new().critical().key_cert_sign().crl_sign().build().map_err(|err| format!("Failed to build KeyUsage: {}",err))?;
    builder.append_extension(key_usage).map_err(|err| format!("Failed to add KeyUsage: {}",err))?;
    let ski = SubjectKeyIdentifier::new().build(&builder.x509v3_context(None, None)).map_err(|err| format!("Failed to build SubjectKeyIdentifier: {}",err))?;
    builder.append_extension(ski).map_err(|err| format!("Failed to add SubjectKeyIdentifier: {}",err))?;
    builder.sign(pkey, MessageDigest::sha256()).map_err(|err| format!("Failed to sign CA certificate: {}",err))?;
    Ok(builder.build())
  }

  pub fn sign_csr(&self,csr: &X509Req,profile: CertProfile,valid_days: u32) -> Result<X509, String> {
    let csr_pub = csr.public_key().map_err(|err| format!("Failed to extract public key from CSR: {}",err))?;
    match csr.verify(&csr_pub) {
      Ok(true) => {}
      Ok(false) => return Err("CSR signature verification failed".to_string()),
      Err(err) => return Err(format!("Error verifying CSR signature: {}",err)),
    }
    let ca_cert = self.cert.expose_secret();
    let ca_key = self.key.expose_secret();
    let mut builder = X509Builder::new().map_err(|err| format!("Failed to create X509Builder: {}",err))?;
    builder.set_version(2).map_err(|err| format!("Failed to set X509 version: {}",err))?;
    let serial = Self::random_serial()?;
    builder.set_serial_number(&serial).map_err(|err| format!("Failed to set serial: {}",err))?;
    builder.set_subject_name(csr.subject_name()).map_err(|err| format!("Failed to set subject name from CSR: {}",err))?;
    builder.set_issuer_name(ca_cert.subject_name()).map_err(|err| format!("Failed to set issuer name: {}",err))?;
    builder.set_pubkey(&csr_pub).map_err(|err| format!("Failed to set public key from CSR: {}",err))?;
    let not_before = Asn1Time::days_from_now(0).map_err(|err| format!("Failed to create not_before time: {}",err))?;
    let not_after = Asn1Time::days_from_now(valid_days).map_err(|err| format!("Failed to create not_after time: {}",err))?;
    builder.set_not_before(&not_before).map_err(|err| format!("Failed to set not_before: {}",err))?;
    builder.set_not_after(&not_after).map_err(|err| format!("Failed to set not_after: {}",err))?;
    let basic_constraints = BasicConstraints::new().critical().build().map_err(|err| format!("Failed to build BasicConstraints: {}",err))?;
    builder.append_extension(basic_constraints).map_err(|err| format!("Failed to add BasicConstraints: {}",err))?;
    let (key_usage, ext_key_usage) = match profile {
      CertProfile::Server => (
        KeyUsage::new().critical().digital_signature().key_encipherment().build().map_err(|err| format!("Failed to build Server KeyUsage: {}",err))?,
        ExtendedKeyUsage::new().server_auth().build().map_err(|err| format!("Failed to build Server ExtendedKeyUsage: {}",err))?,
      ),
      CertProfile::Client => (
        KeyUsage::new().critical().digital_signature().build().map_err(|err| format!("Failed to build Client KeyUsage: {}",err))?,
        ExtendedKeyUsage::new().client_auth().build().map_err(|err| format!("Failed to build Client ExtendedKeyUsage: {}",err))?,
      ),
    };
    builder.append_extension(key_usage).map_err(|err| format!("Failed to add KeyUsage: {}",err))?;
    builder.append_extension(ext_key_usage).map_err(|err| format!("Failed to add ExtendedKeyUsage: {}",err))?;
    let ski = SubjectKeyIdentifier::new().build(&builder.x509v3_context(Some(ca_cert), None)).map_err(|err| format!("Failed to build SubjectKeyIdentifier: {}",err))?;
    builder.append_extension(ski).map_err(|err| format!("Failed to add SubjectKeyIdentifier: {}",err))?;
    let aki = AuthorityKeyIdentifier::new().keyid(true).build(&builder.x509v3_context(Some(ca_cert), None)).map_err(|err| format!("Failed to build AuthorityKeyIdentifier: {}",err))?;
    builder.append_extension(aki).map_err(|err| format!("Failed to add AuthorityKeyIdentifier: {}",err))?;
    if let Ok(extensions) = csr.extensions() {
      for ext in extensions {
        builder.append_extension(ext).map_err(|err| format!("Failed to copy CSR extension: {}",err))?;
      }
    }
    builder.sign(ca_key, MessageDigest::sha256()).map_err(|err| format!("Failed to sign certificate: {}",err))?;
    Ok(builder.build())
  }

  fn random_serial() -> Result<Asn1Integer, String> {
    let mut bn = BigNum::new().map_err(|err| format!("Failed to allocate BigNum: {}",err))?;
    bn.rand(128, MsbOption::MAYBE_ZERO,false).map_err(|err| format!("Failed to generate random serial: {}",err))?;
    bn.to_asn1_integer().map_err(|err| format!("Failed to convert serial to Asn1Integer: {}",err))
  }
}

