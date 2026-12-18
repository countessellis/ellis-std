use crossbeam_channel::Sender;
use std::{
  any::Any,
};

///////////// SubsystemRequest

pub struct SubsystemRequest {
  pub operation: Box<dyn Any + Send>,
  pub response:  Sender<Box<dyn Any + Send>>,
}

