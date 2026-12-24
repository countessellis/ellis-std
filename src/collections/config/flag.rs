///////////// ConfigFlag

#[derive(Debug, Clone)]
pub struct ConfigFlag {
  pub key:   String,
  pub arg:   bool,
  pub value: Option<String>,
}

impl ConfigFlag {
  pub fn new(key: &str, arg: bool, value: Option<&str>) -> Self {
    Self {
      key:  key.to_string(),
      arg:  arg,
      value: match value { Some(value) => Some(value.to_string()), None => None },
    }
  }
}

