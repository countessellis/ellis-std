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
            let response: SubsystemResponse = match *operation.clone() {
              SecretsDBOperation::InsertSecret { label, secret } => {
                log::debug!("Received request to add secret labeled '{}'.",label);
                let _ = self.insert_secret(&label,&secret);
                SubsystemResponse::Ok
              },
              SecretsDBOperation::Exit => {
                exit = true;
                SubsystemResponse::Exit
              },
              SecretsDBOperation::None => SubsystemResponse::None,
            };
            if request.response.send(Box::new(response)).is_err() {
              log::error!("Failed to send response for {} operation.",operation);
            }
            if exit { return; }
          },
          Err(_) => {
            log::error!("Operation sent to SecretsDB wasn't a SecretsDB operation.");
            let response: SubsystemResponse = SubsystemResponse::Error(format!("Operation sent to Database subsystem wasn't a Database operation."));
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

