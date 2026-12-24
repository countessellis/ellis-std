use crate::{
  protocol::*,
};

use super::*;

///////////// CLI

impl CLI {
  pub fn housekeeping(&mut self) -> bool {
    for request in self.listeners.channel("control").try_iter() {
      match request.operation.downcast::<String>() {
        Ok(command) => {
          if !command.is_empty() {
            let parts: Vec<&str> = command.split(" ").collect();
            let response: SubsystemResponse = match parts[0] {
              "prompt" => {
                if parts.len() > 1 {
                  self.config.set(&"prompt".to_string(),&parts[1..].join(" "));
                  SubsystemResponse::Ok
                } else { SubsystemResponse::Error(format!("Prompt update requires a prompt.")) }
              },
              "exit" => SubsystemResponse::Exit,
              _ => SubsystemResponse::Error(format!("Unknown command.")),
            };
            if request.response.send(Box::new(response.clone())).is_err() {
              log::error!("Failed to send response to CLI.");
            }
            match response {
              SubsystemResponse::Exit => return false,
              _ => {},
            }
          } else {}
        },
        Err(operation) => {
          match operation.downcast::<SubsystemOperation>() {
            Ok(operation) => match *operation {
              SubsystemOperation::Exit => return false,
              _ => {},
            },
            Err(_) => log::error!("Failed to decode command."),
          }
        },
      }
    }
    return true;
  }
}
