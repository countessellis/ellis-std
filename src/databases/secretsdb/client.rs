use crossbeam_channel::Sender;

#[cfg(feature = "cert-auth")]
use crate::security::cert_auth::CertProfile;

use super::*;

///////////// SecretsDBClient

pub struct SecretsDBClient;

impl SecretsDBClient {
  pub fn insert_artifact(db: &Sender<SubsystemRequest>, label: &String, artifact: &Artifact) -> Result<(),String> {
    log::debug!("Client submitting request to secrets subsystem to insert a new artifact labeled '{}'.",label);
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::InsertArtifact { label: label.clone(), artifact: artifact.clone() }) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Ok => Ok(()),
          SecretsDBResponse::Error(err) => Err(format!("Append operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  pub fn insert_secret(db: &Sender<SubsystemRequest>, label: &String, secret: &Secret) -> Result<(),String> {
    log::debug!("Client submitting request to secrets subsystem to insert a new secret labeled '{}'.",label);
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::InsertSecret { label: label.clone(), secret: secret.clone() }) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Ok => Ok(()),
          SecretsDBResponse::Error(err) => Err(format!("Append operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  pub fn delete_artifact(db: &Sender<SubsystemRequest>, label: &String) -> Result<(),String> {
    log::debug!("Client submitting request to secrets subsystem to delete artifact labeled '{}'.",label);
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::DeleteArtifact { label: label.clone() }) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Ok => Ok(()),
          SecretsDBResponse::Error(err) => Err(format!("Delete operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  pub fn delete_secret(db: &Sender<SubsystemRequest>, label: &String) -> Result<(),String> {
    log::debug!("Client submitting request to secrets subsystem to delete secret labeled '{}'.",label);
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::DeleteSecret { label: label.clone() }) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Ok => Ok(()),
          SecretsDBResponse::Error(err) => Err(format!("Delete operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  pub fn get_artifact(db: &Sender<SubsystemRequest>, label: &String) -> Result<Artifact,String> {
    log::debug!("Client submitting request to secrets subsystem to get an artifact labeled '{}'.",label);
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::GetArtifact { label: label.clone() }) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Artifact(artifact) => Ok(artifact.clone()),
          SecretsDBResponse::None => Err(format!("Artifact labeled '{}' not found.",label)),
          SecretsDBResponse::Error(err) => Err(format!("Get operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  pub fn get_secret(db: &Sender<SubsystemRequest>, label: &String) -> Result<Secret,String> {
    log::debug!("Client submitting request to secrets subsystem to get a secret labeled '{}'.",label);
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::GetSecret { label: label.clone() }) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Secret(secret) => Ok(secret.clone()),
          SecretsDBResponse::None => Err(format!("Secret labeled '{}' not found.",label)),
          SecretsDBResponse::Error(err) => Err(format!("Get operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  pub fn list_artifacts(db: &Sender<SubsystemRequest>) -> Result<String,String> {
    log::debug!("Client submitting request to secrets subsystem to list artifacts.");
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::ListArtifacts) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Text(artifacts) => Ok(artifacts.clone()),
          SecretsDBResponse::Error(err) => Err(format!("List operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  pub fn list_secrets(db: &Sender<SubsystemRequest>) -> Result<String,String> {
    log::debug!("Client submitting request to secrets subsystem to list secrets.");
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::ListSecrets) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Text(secrets) => Ok(secrets.clone()),
          SecretsDBResponse::Error(err) => Err(format!("List operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  #[cfg(feature = "cert-auth")]
  pub fn sign_cert(db: &Sender<SubsystemRequest>, csr: &SecretBox<X509ReqSecret>, profile: CertProfile, valid_days: u32) -> Result<Artifact,String> {
    log::debug!("Client submitting request to secrets subsystem to sign a cert.");
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::SignCert { csr: csr.clone(), profile: profile.clone(), valid_days: valid_days.clone() }) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Artifact(artifact) => Ok(artifact.clone()),
          SecretsDBResponse::Error(err) => Err(format!("Cert signing operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  #[cfg(feature = "cert-auth")]
  pub fn ca_cert(db: &Sender<SubsystemRequest>) -> Result<Artifact,String> {
    log::debug!("Client submitting request to secrets subsystem for CA cert.");
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::CACert) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Artifact(artifact) => Ok(artifact.clone()),
          SecretsDBResponse::Error(err) => Err(format!("Cert signing operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }

  pub fn exit(db: &Sender<SubsystemRequest>) -> Result<(),String> {
    log::debug!("Client submitting request to exit.");
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::Exit) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Exit => Ok(()),
          SecretsDBResponse::Error(err) => Err(format!("List operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }
}
