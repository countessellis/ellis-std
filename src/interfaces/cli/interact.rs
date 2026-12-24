use std::{
  thread,
  time::Duration,
};

use super::cli::CLI;
use super::defaults::*;
use crate::protocol::*;


///////////// CLI

impl CLI {
  pub(super) fn interact(&mut self) {
    println!("
{}
------------------------
  Type 'exit' to quit.
------------------------
",self.config.get("intro"));
    loop {
      let request: String = match self.read_line() {
        Ok(Some(line)) => line.trim().to_string(),
        Ok(None) => {
          println!("Goodbye!");
          break;
        },
        Err(err) => {
          eprintln!("ERROR: {}", err);
          break;
        },
      };
      if !request.is_empty() { self.history.insert(&request); }
      match SubsystemRequest::send::<String,SubsystemResponse>(&self.subsystems.channel("backend"),request.trim().to_string()) {
        Ok(response) => {
          match response {
            SubsystemResponse::Text(response) => println!("{}",response),
            SubsystemResponse::Error(err) => eprintln!("ERROR: {}",err),
            SubsystemResponse::Exit => {
              crate::protocol::trigger_shutdown();
              println!("Goodbye!");
              break;
            },
            _ => eprintln!("ERROR: Unexpected response from backend."),
          }
        },
        Err(err) => eprintln!("Failed to get a response from backend: {}",err),
      }
      thread::sleep(Duration::from_secs(DEFAULT_WAIT));
    }
  }
}
