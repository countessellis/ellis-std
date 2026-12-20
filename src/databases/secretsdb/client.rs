use crossbeam_channel::Sender;

use super::protocol::*;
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
  pub fn get_artifact(db: &Sender<SubsystemRequest>, label: &String) -> Result<Artifact,String> {
    log::debug!("Client submitting request to secrets subsystem to get an artifact labeled '{}'.",label);
    match SubsystemRequest::send::<SecretsDBOperation,SecretsDBResponse>(db,SecretsDBOperation::GetArtifact { label: label.clone() }) {
      Ok(response) => {
        match response {
          SecretsDBResponse::Artifact(artifact) => Ok(artifact.clone()),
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
          SecretsDBResponse::Error(err) => Err(format!("Get operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }
}
