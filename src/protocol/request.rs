use crossbeam_channel::{bounded,Sender};
use std::{
  any::Any,
};

///////////// SubsystemRequest

pub struct SubsystemRequest {
  pub operation: Box<dyn Any + Send>,
  pub response:  Sender<Box<dyn Any + Send>>,
}

impl SubsystemRequest {
  pub fn send<Operation,Response>(subsystem: &Sender<SubsystemRequest>, operation: Operation) -> Result<Response, String>
  where
    Operation: Any + Send,
    Response:  Any + Send,
  {
    let (tx, rx) = bounded::<Box<dyn Any + Send>>(1);
    let request = SubsystemRequest {
      operation: Box::new(operation),
      response: tx,
    };
    if subsystem.send(request).is_err() { return Err(format!("Failed to send append request to subsystem.")); }
    match rx.recv() {
      Ok(response) => match response.downcast::<Response>() {
        Ok(response) => Ok(*response),
        Err(_) => Err(format!("Failed to receive unwrap response from subsystem")),
      },
      Err(err) => Err(format!("Failed to receive response from subsystem: {}",err)),
    }
  }

  pub fn send_async<Operation>(subsystem: &Sender<SubsystemRequest>, operation: Operation) -> Result<(), String>
  where Operation: Any + Send,
  {
    let (tx, _rx) = bounded::<Box<dyn Any + Send>>(1);
    let request = SubsystemRequest {
      operation: Box::new(operation),
      response:  tx,
    };
    let _ = subsystem.send(request).is_err();
    Ok(())
  }
}

