use chrono::Utc;

use super::*;

use super::defaults::*;

///////////// SecretsDB

impl SecretsDB {
  pub(crate) fn housekeeping(&mut self) {
    let now: u64 = Utc::now().timestamp_millis() as u64;
    if self.pending && now - self.last_save > MIN_SAVE {
      self.save();
      self.last_save = now;
    }
  }
}

