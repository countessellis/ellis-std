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

  pub fn channel(&mut self, name: &str) -> Sender<SubsystemRequest> {
    self.subsystems.entry(name.to_string()).or_insert_with(|| {
      log::warn!("Subsystem {} not found. Creating a disconnected fallback.",name);
      let (tx,rx) = unbounded::<SubsystemRequest>();
      std::mem::drop(rx); 
      tx
    }).clone()
  }
}  
