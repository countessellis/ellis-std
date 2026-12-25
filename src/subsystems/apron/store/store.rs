use crossbeam_channel::Receiver;
use std::{
  collections::HashMap,
  fs,
  thread,
};

use super::*;

///////////// ApronStore

pub struct ApronStore {
  pub server:       ApronFrame,
  pub users:        ApronUsers,
  pub logstore:     ApronLogStore,
  pub requests:     HashMap<(ApronId,ApronId),(ApronId,ApronMessage)>,
}

impl ApronStore {
  pub fn init(config: &ApronConfig, requests: Receiver<SubsystemRequest>) -> Result<(),String>{
    log::info!("Initializing Apron Store...");
    if config.cache_dir.is_empty() {
      log::error!("Cache directory not defined in config, Apron Store cannot be initialized.");
      return Err(format!("Cache directory not defined in config, Apron Store cannot be initialized"));
    }
    if config.clean_cache {
      log::info!("Cleaning old cache.");
      if let Ok(entries) = fs::read_dir(&config.cache_dir) {
        for entry in entries.flatten() {
          let entry_path = entry.path();
          if let Ok(file_type) = entry.file_type() {
            if file_type.is_dir() {
              let _ = fs::remove_dir_all(&entry_path);
            } else {
              let _ = fs::remove_file(&entry_path);
            }
          }
        }
      }
    }
    match fs::create_dir_all(&config.cache_dir) {
      Ok(()) => log::info!("Created cache directory {} if absent.",config.cache_dir),
      Err(_) => {
        log::error!("Failed to create cache directory {}.",config.cache_dir);
        return Err(format!("Failed to create cache directory {}.",config.cache_dir));
      },
    }
    let server_frame: ApronFrame = ApronFrame::Server {
      apron:        APRON_VERSION,
      auth:         APRON_SUPPORTED_AUTH.iter().map(|auth| auth.to_string()).collect(),
      signup:       Some(APRON_SUPPORTED_SIGNUP.iter().map(|signup| signup.to_string()).collect()),
      title:        { let title: String = config.server_title.clone(); if title.is_empty() { None } else { Some(title) } },
      description:  { let description: String = config.server_description.clone(); if description.is_empty() { None } else { Some(description) } },
      capabilities: Some(APRON_CAPABILITIES.iter().map(|capability| capability.to_string()).collect()),
      welcome:      { let welcome: String = config.server_welcome.clone(); if welcome.is_empty() { None } else { Some(welcome) } },
      ping:         Some(30),
    };
    let mut logstore: ApronLogStore = match ApronLogStore::new(config) {
      Some(logstore) => logstore,
      None => {
        log::error!("Failed to create Log Store, aborting initialization of Apron Store.");
        return Err(format!("Failed to create Log Store, aborting initialization of Apron Store."));
      },
    };
    let mut store: Self = Self {
      server:       server_frame,
      users:        logstore.users(),
      logstore:     logstore,
      requests:     HashMap::new(),
    };
    thread::spawn({
      let requests = requests.clone();
      move || {
        store.engine(requests);
      }
    });
    Ok(())
  }

  pub fn new_user(&mut self,scheme: &str) -> Result<(ApronUser,Option<ApronToken>),String> {
    match scheme {
      "guest" => {
        match self.users.new_guest() {
          Some((guest,token)) => Ok((guest,Some(token))),
          None        => Err(format!("New guest somehow already exists")),
        }
      },
      _ => Err(format!("Unsupported auth scheme {}",scheme)),
    }
  }

  pub fn update_user(&mut self, req_id: &ApronId, user: &ApronUser) -> Result<ApronUser,ApronError> {
    self.users.update_user(req_id,user)
  }

  pub fn create_room(&mut self, title: Option<String>, description: Option<String>) -> ApronId {
    let id: ApronId = self.logstore.next();
    let room: ApronRoom = self.logstore.rooms.create_room(&id.clone(),&Some(id.clone()),title,description);
    let _ = self.logstore.store(&room.to_log(&id));
    id
  }
}
