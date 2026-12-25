use super::defaults::*;

///////////// ApronConfig

#[derive(Clone,Debug)]
pub struct ApronConfig {
  pub cache_dir:                String,
  pub apron_log_dir:            String,
  pub clean_cache:              bool,
  pub server_title:             String,
  pub server_description:       String,
  pub server_welcome:           String,
  pub default_room:             String,
  pub default_room_title:       String,
  pub default_room_description: String,
}

impl Default for ApronConfig {
  fn default() -> Self {
    Self {
      cache_dir:                DEFAULT_APRON_CACHE_DIR.to_string(),
      apron_log_dir:            DEFAULT_APRON_LOG_DIR.to_string(),
      clean_cache:              false,
      server_title:             DEFAULT_APRON_SERVER_TITLE.to_string(),
      server_description:       DEFAULT_APRON_SERVER_DESCRIPTION.to_string(),
      server_welcome:           DEFAULT_APRON_SERVER_WELCOME.to_string(),
      default_room:             DEFAULT_APRON_ROOM.to_string(),
      default_room_title:       DEFAULT_APRON_ROOM_TITLE.to_string(),
      default_room_description: DEFAULT_APRON_ROOM_DESCRIPTION.to_string(),
    }
  }
}
