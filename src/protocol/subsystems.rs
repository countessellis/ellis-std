use crossbeam_channel::{unbounded,Receiver,Sender};

use crate::collections::HashMap;

use super::*;

///////////// Subsystems

#[derive(Debug, Clone)]
pub struct Subsystems {
  subsystems: HashMap<String,Sender<SubsystemRequest>>,
}

impl Default for Subsystems {
  fn default() -> Self {
    Self { subsystems: HashMap::new() }
  }
}

impl Subsystems {
  pub fn add(&mut self, name: &str) -> Receiver<SubsystemRequest> {
    log::info!("Adding {} subsystem.",name);
    let (tx,rx) = unbounded::<SubsystemRequest>();
    self.subsystems.insert(name.to_string(),tx);
    rx
  }

  pub fn join(&mut self, name: &str, channel: &Sender<SubsystemRequest>) {
    self.subsystems.insert(name.to_string(),channel.clone());
  }

  pub fn channel(&mut self, name: &str) -> Sender<SubsystemRequest> {
    self.subsystems.entry(name.to_string()).or_insert_with(|| {
      log::warn!("Subsystem {} not found. Creating a disconnected fallback.",name);
      let (tx,rx) = unbounded::<SubsystemRequest>();
      std::mem::drop(rx); 
      tx
    }).clone()
  }

  pub fn exit_all(&self) {
    for (name,tx) in &self.subsystems {
      if let Err(err) = SubsystemRequest::send_async(tx,SubsystemOperation::Exit) {
        log::warn!("Failed to send exit to subsystem '{}': {}",name,err);
      }
    }
  }

  pub fn finalize(&self) {
    let shutdown_target = self.clone();
    crate::protocol::on_shutdown(move || {
      shutdown_target.exit_all();
    });
  }
}  

///////////// SubsystemListeners

#[derive(Debug, Clone)]
pub struct SubsystemListeners {
  listeners: HashMap<String,Receiver<SubsystemRequest>>,
}

impl Default for SubsystemListeners {
  fn default() -> Self {
    Self { listeners: HashMap::new() }
  }
}

impl SubsystemListeners {
  pub fn add(&mut self, name: &str) -> Sender<SubsystemRequest> {
    log::info!("Adding {} listener.",name);
    let (tx,rx) = unbounded::<SubsystemRequest>();
    self.listeners.insert(name.to_string(),rx);
    tx
  }

  pub fn join(&mut self, name: &str, channel: &Receiver<SubsystemRequest>) {
    self.listeners.insert(name.to_string(),channel.clone());
  }

  pub fn channel(&mut self, name: &str) -> Receiver<SubsystemRequest> {
    self.listeners.entry(name.to_string()).or_insert_with(|| {
      log::warn!("Listener {} not found. Creating a disconnected fallback.",name);
      let (tx,rx) = unbounded::<SubsystemRequest>();
      std::mem::drop(tx); 
      rx
    }).clone()
  }
}  
