use crate::collections::Config;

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

impl ApronConfig {
  pub fn from_config(config: &Config) -> Self {
    let mut apron_config: Self = Default::default();
    if let Some(cache_dir) = config.get_as_string("cache_dir") { apron_config.cache_dir = cache_dir }
    if let Some(apron_log_dir) = config.get_as_string("apron_log_dir") { apron_config.apron_log_dir = apron_log_dir }
    if let Some(clean_cache) = config.get_as_bool("clean_cache") { apron_config.clean_cache = clean_cache }
    if let Some(server_title) = config.get_as_string("server_title") { apron_config.server_title = server_title }
    if let Some(server_description) = config.get_as_string("server_description") { apron_config.server_description = server_description }
    if let Some(server_welcome) = config.get_as_string("server_welcome") { apron_config.server_welcome = server_welcome }
    if let Some(default_room) = config.get_as_string("default_room") { apron_config.default_room = default_room }
    if let Some(default_room_title) = config.get_as_string("default_room_title") { apron_config.default_room_title = default_room_title }
    if let Some(default_room_description) = config.get_as_string("default_room_description") { apron_config.default_room_description = default_room_description }
    apron_config
  }
}
