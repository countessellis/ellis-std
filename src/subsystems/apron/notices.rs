use serde::{Deserialize,Serialize};

use crate::collections::HashMap;

use super::*;


///////////// ApronNotices

#[derive(Clone,Debug)]
pub struct ApronNotices {
  pub server:  ApronMessages,
  pub room:    HashMap<ApronId,ApronMessages>,
  pub private: HashMap<ApronId,ApronMessages>,
}

impl Default for ApronNotices {
  fn default() -> Self {
    Self {
      server:  Default::default(),
      room:    HashMap::new(),
      private: HashMap::new(),
    }
  }
}

impl ApronNotices {
  pub fn for_server(&mut self, message: &ApronMessage) {
    self.server.push(message);
  }

  pub fn for_room(&mut self, room_id: &ApronId, message: &ApronMessage) {
    let room = self.room.entry(room_id.clone()).or_default();
    room.push(message);
  }

  pub fn for_user(&mut self, user_id: &ApronId, message: &ApronMessage) {
    let user = self.private.entry(user_id.clone()).or_default();
    user.push(message);
  }

  pub fn new_notices(&self, user_id: &ApronId, rooms: &Vec<ApronId>, last: &ApronId) -> Vec<ApronLog> {
    let Some(last) = last.to_time() else { return Vec::new(); };
    let mut notices: Vec<ApronMessage> = self.server.messages.iter().filter(|(id,_)| { id.to_time().is_some_and(|id| id > last) }).map(|(_,message)| message.clone()).collect();
    for room_id in rooms {
      if let Some(room) = self.room.get(room_id) {
        notices.extend(room.messages.iter().filter(|(id,_)| { id.to_time().is_some_and(|id| id > last) }).map(|(_,message)| message.clone()));
      }
    }
    if let Some(user) = self.private.get(user_id) {
      notices.extend(user.messages.iter().filter(|(id,_)| { id.to_time().is_some_and(|id| id > last) }).map(|(_,message)| message.clone()));
    }
    notices.into_iter().filter_map(|message| {
      let log_id = message.log_id.clone()?;
      Some(ApronLog {
        log_id,
        payload: ApronLogPayload::Message(message),
      })
    }).collect()
  }
}
