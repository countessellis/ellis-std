use crossbeam_channel::Sender;
use std::{
  thread,
};

use crate::collections::Config;
use crate::protocol::*;

///////////// CLI

#[derive(Debug,Clone)]
pub struct CLI {
  pub(super) config:     Config,
  pub(super) subsystems: Subsystems,
}

impl CLI {
  pub fn init(config: &Config, channel: &Sender<SubsystemRequest>) {
    log::info!("Initializing CLI...");
    let mut subsystems: Subsystems = Default::default();
    subsystems.join("backend",channel);
    let mut cli: Self = Self {
      config:     config.clone(),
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
