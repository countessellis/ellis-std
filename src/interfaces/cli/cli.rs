use crossbeam_channel::{Receiver,Sender};
use std::{
  thread,
};

use crate::{
  collections::Config,
  interfaces::history::History,
  protocol::*,
};

///////////// CLI

#[derive(Debug,Clone)]
pub struct CLI {
  pub(super) config:     Config,
  pub(super) history:    History,
  pub(super) subsystems: Subsystems,
  pub(super) listeners:  SubsystemListeners,
}

impl CLI {
  pub fn init(config: &Config, outgoing: &Sender<SubsystemRequest>, incoming: &Receiver<SubsystemRequest>) {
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
