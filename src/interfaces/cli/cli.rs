use crossbeam_channel::Sender;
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
}

impl CLI {
  pub fn init(config: &Config, channel: &Sender<SubsystemRequest>) {
    log::info!("Initializing CLI...");
    let mut subsystems: Subsystems = Default::default();
    subsystems.join("backend",channel);
    let mut cli: Self = Self {
      config:     config.clone(),
      history:    History::new(),
      subsystems: subsystems,
    };
    thread::spawn({
      move || {
        cli.interact();
      }
    });
    log::info!("Successfully initialized vault.");
  }
}
