use crossbeam_channel::Receiver;

use super::*;

///////////// SecretsDB

impl SecretsDB {
  pub(super) fn engine(&mut self, requests: Receiver<SubsystemRequest>) {
    loop {
      let mut exit: bool = false;
      for request in requests.try_iter() {
        match request.operation.downcast::<SecretsDBOperation>() {
          Ok(operation) => {
            let response: SecretsDBResponse = if let Err(err) = Self::validate_label(&operation) { SecretsDBResponse::Error(err) } else { match *operation.clone() {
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
              SecretsDBOperation::DeleteArtifact { label } => {
                log::debug!("Received request to delete artifact labeled '{}'.",label);
                match self.delete_artifact(&label) {
                  Some(()) => SecretsDBResponse::Ok,
                  None     => SecretsDBResponse::None,
                }
              },
              SecretsDBOperation::DeleteSecret { label } => {
                log::debug!("Received request to delete secret labeled '{}'.",label);
                match self.delete_secret(&label) {
                  Some(()) => SecretsDBResponse::Ok,
                  None     => SecretsDBResponse::None,
                }
              },
              SecretsDBOperation::ListArtifacts => {
                log::debug!("Received request to list artifacts.");
                SecretsDBResponse::Text(format!("{}",self.artifacts))
              },
              SecretsDBOperation::ListSecrets => {
                log::debug!("Received request to list secrets.");
                SecretsDBResponse::Text(format!("{}",self.secrets))
              },
              #[cfg(feature = "cert-auth")]
              SecretsDBOperation::SignCert { csr, profile, valid_days } => {
                log::debug!("Received certificate signing request.");
                match self.ca.sign_csr(csr.expose_secret(), profile, valid_days) {
                  Ok(cert) => match DecodedArtifact::x509(cert).encode() {
                    Ok(artifact) => SecretsDBResponse::Artifact(artifact),
                    Err(err) => SecretsDBResponse::Error(format!("Failed to encode signed certificate: {}", err)),
                  },
                  Err(err) => SecretsDBResponse::Error(err),
                }
              },
              #[cfg(feature = "cert-auth")]
              SecretsDBOperation::CACert => {
                log::debug!("Received request for CA certificate.");
                match self.ca_cert() {
                  Some(artifact) => SecretsDBResponse::Artifact(artifact),
                  None           => SecretsDBResponse::None,
                }
              },
              SecretsDBOperation::Exit => {
                exit = true;
                self.save();
                SecretsDBResponse::Exit
              },
              SecretsDBOperation::None => SecretsDBResponse::None,
            }};
            if request.response.send(Box::new(response)).is_err() {
              log::error!("Failed to send response for {} operation.",operation);
            }
            if exit { 
              return;
            }
          },
          Err(operation) => {
            match operation.downcast::<SubsystemOperation>() {
              Ok(operation) => match *operation {
                SubsystemOperation::Exit => {
                  if request.response.send(Box::new(SubsystemResponse::Exit)).is_err() {
                    log::error!("Failed to send response for {} operation.",operation);
                  }
                  return;
                },
                _ => {},
              },
              Err(_) => {},
            }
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

