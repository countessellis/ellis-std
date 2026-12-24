use crossbeam_channel::{Receiver,Sender};
use std::{
  thread,
};

use crate::{
  interfaces::History,
  protocol::*,
};

use super::*;

///////////// CLI

#[derive(Debug,Clone)]
pub struct CLI {
  pub(super) config:     CLIConfig,
  pub(super) history:    History,
  pub(super) subsystems: Subsystems,
  pub(super) listeners:  SubsystemListeners,
}

impl CLI {
  pub fn init(config: &CLIConfig, outgoing: &Sender<SubsystemRequest>, incoming: &Receiver<SubsystemRequest>) {
    log::info!("Initializing CLI...");
    let mut subsystems: Subsystems = Default::default();
    let mut listeners:  SubsystemListeners = Default::default();
    subsystems.join("backend",outgoing);
    listeners.join("control",incoming);
    let mut cli: Self = Self {
      config:     config.clone(),
      history:    History::new(),
      subsystems: subsystems,
      listeners:  listeners,
    };
    thread::spawn({
      move || {
        cli.interact();
      }
    });
    log::info!("Successfully initialized vault.");
  }
}
