use crossbeam_channel::Sender;

use crate::{
  collections::HashMap,
  security::secrets::{PrivateKeySecret,X509Secret},
};
#[cfg(all(feature = "cert-auth",feature = "secretsdb"))]
use crate::{
  security::cert_auth::*,
  databases::secretsdb::*,
};

use super::*;
use super::defaults::*;

///////////// ServerCerts

#[derive(Clone,Debug)]
pub struct ServerCerts {
  pub certs: HashMap<String,TlsCertBundle>,
  pub alts:  HashMap<String,String>,
}

impl ServerCerts {
  pub fn new() -> Self {
    Self {
      certs: HashMap::new(),
      alts:  HashMap::new(),
    }
  }

  pub fn insert(&mut self, hostname: &String, cert: &X509Secret, chain: &Vec<X509Secret>, key: &PrivateKeySecret) -> Option<TlsCertBundle> {
    let bundle: TlsCertBundle = TlsCertBundle::bundle(cert,chain,key);
    if let Some(sans) = cert.subject_alt_names() {
      for entry in sans {
        if let Some(dns) = entry.dnsname() && dns != hostname.as_str() {
          self.alts.insert(dns.to_string(),hostname.clone());
        }
      }
    }
    self.certs.insert(hostname.to_string(),bundle)
  }

  pub fn get(&mut self, hostname: &String) -> Option<TlsCertBundle> {
    let hostname: &String = if self.certs.contains_key(hostname) {
      hostname
    } else {
      match self.alts.get(hostname) { Some(hostname) => hostname, None => return None }
    };
    self.certs.get(hostname).cloned()
  }

  #[cfg(all(feature = "cert-auth",feature = "secretsdb"))]
  pub fn from_db(&mut self, db: &Sender<SubsystemRequest>, hostnames: &Vec<String>) -> Result<(),String> {
    let key_label:  String = format!("{}.key.pem",hostnames[0]);
    let cert_label: String = format!("{}.cert.pem",hostnames[0]);
    let cert = match SecretsDBClient::get_artifact(&db,&cert_label) {
      Ok(artifact) => {
        match artifact.decode() {
          Ok(decoded) => match decoded {
            DecodedArtifact::X509(cert) => Some(cert),
            _ => None,
          },
          Err(_) => None,
        }
      },
      Err(_) => None
    };
    let key = match SecretsDBClient::get_artifact(&db,&key_label) {
      Ok(artifact) => {
        match artifact.decode() {
          Ok(decoded) => match decoded {
            DecodedArtifact::Rsa(key) => Some(key),
            _ => None,
          },
          Err(_) => None,
        }
      },
      Err(_) => None
    };
    if let (Some(cert),Some(key)) = (cert,key) {
      let bundle: TlsCertBundle = TlsCertBundle::bundle(cert.expose_secret(),&Vec::new(),key.expose_secret());
      for hostname in &hostnames[1..] {
        self.alts.insert(hostname.to_string(),hostnames[0].clone());
      }
      self.certs.insert(hostnames[0].clone(),bundle);
      Ok(())
    } else { self.new_from_db(db,hostnames) }
  }

  #[cfg(all(feature = "cert-auth",feature = "secretsdb"))]
  pub fn new_from_db(&mut self, db: &Sender<SubsystemRequest>, hostnames: &Vec<String>) -> Result<(),String> {
    if !hostnames.is_empty() {
      let (csr,key) = match CA::generate_csr(&hostnames[0],hostnames,DEFAULT_KEY_SIZE) {
        Ok((csr,key)) => (csr,key),
        Err(err)      => return Err(format!("Failed to generate signing request: {}",err)),
      };
      let cert: Artifact = match SecretsDBClient::sign_cert(&db,&csr,CertProfile::Server,DEFAULT_VALID) {
        Ok(cert) => cert,
        Err(err) => return Err(format!("Failed to sign certificate: {}",err)),
      };
      let decoded = match cert.decode() {
        Ok(decoded) => match decoded {
          DecodedArtifact::X509(cert) => cert,
          _ => return Err(format!("Failed to decode signed certificate")),
        },
        Err(err) => return Err(format!("Failed to decode signed certificate: {}",err)),
      };
      let bundle: TlsCertBundle = TlsCertBundle::bundle(decoded.expose_secret(),&Vec::new(),key.expose_secret());
      for hostname in &hostnames[1..] {
        self.alts.insert(hostname.to_string(),hostnames[0].clone());
      }
      self.certs.insert(hostnames[0].clone(),bundle);
      let key = match DecodedArtifact::Rsa(key).encode() {
        Ok(key)  => key,
        Err(err) => return Err(format!("Failed to encode private key: {}", err)),
      };
      let key_label:  String = format!("{}.key.pem",hostnames[0]);
      let cert_label: String = format!("{}.cert.pem",hostnames[0]);
      match SecretsDBClient::insert_artifact(&db,&key_label,&key) {
        Ok(()) => (),
        Err(err) => return Err(format!("Failed to store key as {}: {}",key_label,err)),
      }
      match SecretsDBClient::insert_artifact(&db,&cert_label,&cert) {
        Ok(()) => (),
        Err(err) => return Err(format!("Failed to store cert as {}: {}",cert_label,err)),
      }
      Ok(())
    } else { Err(format!("Hostnames empty")) }
  }
}

