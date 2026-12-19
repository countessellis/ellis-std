use std::{
  io::{stdin,stdout,Write},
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
      let prompt = self.config.get("prompt");
      print!("{}",prompt);
      stdout().flush().ok();
      let mut request = String::new();
      let _ = stdin().read_line(&mut request);
      match SubsystemRequest::send::<String,SubsystemResponse>(&self.subsystems.channel("backend"),request.trim().to_string()) {
        Ok(response) => {
          match response {
            SubsystemResponse::Text(response) => println!("{}",response),
            SubsystemResponse::Error(err) => eprintln!("ERROR: {}",err),
            SubsystemResponse::Exit => break,
            _ => eprintln!("ERROR: Unexpected response from backend."),
          }
        },
        Err(err) => eprintln!("Failed to get a response from backend: {}",err),
      }
      thread::sleep(Duration::from_secs(DEFAULT_WAIT));
    }
  }
}
