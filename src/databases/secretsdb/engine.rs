use crossbeam_channel::Receiver;

use super::protocol::*;

use super::*;

///////////// SecretsDB

impl SecretsDB {
  pub(super) fn engine(&mut self, requests: Receiver<SubsystemRequest>) {
    loop {
      let mut exit: bool = false;
      for request in requests.try_iter() {
        match request.operation.downcast::<SecretsDBOperation>() {
          Ok(operation) => {
            let response: SecretsDBResponse = match *operation.clone() {
              SecretsDBOperation::InsertArtifact { label, artifact } => {
                log::debug!("Received request to add artifact labeled '{}'.",label);
                let _ = self.insert_artifact(&label,&artifact);
                SecretsDBResponse::Ok
              },
              SecretsDBOperation::InsertSecret { label, secret } => {
                log::debug!("Received request to add secret labeled '{}'.",label);
                let _ = self.insert_secret(&label,&secret);
                SecretsDBResponse::Ok
              },
              SecretsDBOperation::GetArtifact { label } => {
                log::debug!("Received request to get artifact labeled '{}'.",label);
                match self.get_artifact(&label) {
                  Some(artifact) => SecretsDBResponse::Artifact(artifact),
                  None           => SecretsDBResponse::None,
                }
              },
              SecretsDBOperation::GetSecret { label } => {
                log::debug!("Received request to get secret labeled '{}'.",label);
                match self.get_secret(&label) {
                  Some(secret) => SecretsDBResponse::Secret(secret),
                  None         => SecretsDBResponse::None,
                }
              },
              SecretsDBOperation::Exit => {
                exit = true;
                SecretsDBResponse::Exit
              },
              SecretsDBOperation::None => SecretsDBResponse::None,
            };
            if request.response.send(Box::new(response)).is_err() {
              log::error!("Failed to send response for {} operation.",operation);
            }
            if exit { return; }
          },
          Err(_) => {
            log::error!("Operation sent to SecretsDB wasn't a SecretsDB operation.");
            let response: SecretsDBResponse = SecretsDBResponse::Error(format!("Operation sent to Database subsystem wasn't a Database operation."));
            if request.response.send(Box::new(response)).is_err() {
              log::error!("Failed to send response for subsystem error.");
            }
          },
        }
      }
      self.housekeeping();
    }
  }
}

