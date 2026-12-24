use std::{
  collections::HashMap,
  env::args,
};

use super::*;

///////////// Configurator

#[derive(Debug, Clone)]
pub struct Configurator {
  pub defaults:  HashMap<String,String>,
  pub file:      Option<(String,String)>,
  pub ignore:    Vec<String>,
  pub arguments: Vec<String>,
  pub switches:  HashMap<String,ConfigFlag>,
  pub flags:     HashMap<String,ConfigFlag>,
}

impl Configurator {
  pub fn to_config(&self) -> Config {
    log::debug!("Setting config defaults.");
    let mut config: Config = Config { config: self.defaults.clone() };
    if let Some((ref config_dir,ref config_file)) = self.file {
      config.from_file(&config_dir,&config_file);
    }
    log::debug!("Reading config from arguments.");
    let mut args = args().skip(1);
    let mut raw: usize = 0;
    while let Some(arg) = args.next() {
      match arg.as_str() {
        option if self.ignore.contains(&option.to_string()) => {},
        option if option.starts_with("--") => {
          if let Some(switch) = self.switches.get(&option.to_string()) {
            if switch.arg {
              match args.next() {
                Some(value) => { config.set(&switch.key,&value.to_string()); },
                None => {},
              }
            } else if let Some(ref value) = switch.value {
              config.set(&switch.key,&value);
            } else {
              config.set(&switch.key,&"true".to_string());
            }
          } else if let Some(option) = option.strip_prefix("--") {
            match args.next() {
              Some(value) => { config.set(&option.to_string(),&value.to_string()); },
              None => {},
            }
          }
        },
        option if option.starts_with("-") => {
          if let Some(option) = option.strip_prefix("-") {
            if option.len() > 1 {
              for flag in option.chars() {
                if let Some(flag) = self.flags.get(&format!("-{}",flag)) && !flag.arg {
                  if let Some(ref value) = flag.value {
                    config.set(&flag.key,&value);
                  } else {
                    config.set(&flag.key,&"true".to_string());
                  }
                }
              }
            } else {
              if let Some(flag) = self.flags.get(&format!("-{}",option)) {
                if flag.arg {
                  match args.next() {
                    Some(value) => { config.set(&flag.key,&value.to_string()); },
                    None => {},
                  }
                } else if let Some(ref value) = flag.value {
                  config.set(&flag.key,&value);
                } else {
                  config.set(&flag.key,&"true".to_string());
                }
              }
            }
          }
        },
        value => {
          if raw < self.arguments.len() {
            config.set(&self.arguments[raw],&value.to_string());
            raw += 1;
          }
        },
      }
    }
    config
  }
}
