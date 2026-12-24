use super::*;

///////////// Config

impl Config {
  pub fn get_as_bool(&self, parameter: impl AsRef<str>) -> Option<bool> {
    match self.config.get(parameter.as_ref()) {
      Some(value) => match value.to_lowercase().parse::<bool>() {
        Ok(value) => Some(value),
        Err(_)    => None,
      },
      None => None,
    }
  }

  pub fn set_from_bool(&mut self, parameter: impl AsRef<str>, value: bool) -> Option<String> {
    self.set(parameter,value.to_string())
  }

  pub fn get_as_string(&self, parameter: impl AsRef<str>) -> Option<String> {
    self.config.get(parameter.as_ref()).cloned()
  }

  pub fn set_from_string(&mut self, parameter: impl AsRef<str>, value: impl AsRef<str>) -> Option<String> {
    self.set(parameter,value)
  }

  pub fn get_as_u64(&self, parameter: impl AsRef<str>) -> Option<u64> {
    match self.config.get(parameter.as_ref()) {
      Some(value) => match value.parse::<u64>() {
        Ok(value) => Some(value),
        Err(_)    => None,
      },
      None => None,
    }
  }

  pub fn set_from_unsigned(&mut self, parameter: impl AsRef<str>, value: impl Into<u64>) -> Option<String> {
    self.set(parameter,value.into().to_string())
  }

  pub fn get_as_i64(&self, parameter: impl AsRef<str>) -> Option<i64> {
    match self.config.get(parameter.as_ref()) {
      Some(value) => match value.parse::<i64>() {
        Ok(value) => Some(value),
        Err(_)    => None,
      },
      None => None,
    }
  }

  pub fn set_from_signed(&mut self, parameter: impl AsRef<str>, value: impl Into<i64>) -> Option<String> {
    self.set(parameter,value.into().to_string())
  }

  pub fn get_as_f64(&self, parameter: impl AsRef<str>) -> Option<f64> {
    match self.config.get(parameter.as_ref()) {
      Some(value) => match value.parse::<f64>() {
        Ok(value) => Some(value),
        Err(_)    => None,
      },
      None => None,
    }
  }

  pub fn set_from_float(&mut self, parameter: impl AsRef<str>, value: impl Into<f64>) -> Option<String> {
    self.set(parameter,value.into().to_string())
  }

}

