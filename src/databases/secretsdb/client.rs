use crossbeam_channel::Sender;

use super::protocol::*;
use super::*;

///////////// SecretsDBClient

pub struct SecretsDBClient;

impl SecretsDBClient {
  pub fn insert_secret(db: &Sender<SubsystemRequest>, label: &String, secret: &Secret) -> Result<(),String> {
    log::debug!("Client submitting request to secrets subsystem to insert a new secret labeled '{}'.",label);
    match SubsystemRequest::send::<SecretsDBOperation,SubsystemResponse>(db,SecretsDBOperation::InsertSecret { label: label.clone(), secret: secret.clone() }) {
      Ok(response) => {
        match response {
          SubsystemResponse::Ok => Ok(()),
          SubsystemResponse::Error(err) => Err(format!("Append operation failed: {}",err)),
          _ => Err(format!("Unexpected response from database, wrong message type!")),
        }
      },
      Err(err) => Err(format!("Failed to receive response from database: {}",err)),
    }
  }
}
