use chrono::Utc;

use super::*;

use super::defaults::*;

///////////// SecretsDB

impl SecretsDB {
  pub(crate) fn housekeeping(&mut self) {
    if self.pending && (Utc::now().timestamp_millis() as u64) - self.last_save > MIN_SAVE {
      
    }
  }
}

