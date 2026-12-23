use crate::collections::HashMap;
use std::fmt;

use super::*;

///////////// Secrets

#[derive(Debug)]
pub struct Secrets {
  pub secrets: HashMap<String,Secret>,
}

impl fmt::Display for Secrets {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let label_width: usize = self.secrets.iter().map(|(label,_)| label.len()).max().unwrap_or(0);
    let key_width: usize = self.secrets.iter().map(|(_,secret)| secret.key.len()).max().unwrap_or(0);
    let value_width: usize = self.secrets.iter().map(|(_,secret)| format!("{:?}",secret.value).len()).max().unwrap_or(0);
    let header: String = format!("    {:<label_width$}   {:<key_width$} {:value_width$}","Label","Key","Value");
    let secrets: String = self.secrets.iter().filter(|(label, _)| !label.starts_with('_')).map(|(label,secret)| { format!("    {:<label_width$}   {:<key_width$} {:value_width$}",label,secret.key,"[REDACTED]") }).collect::<Vec<String>>().join("\n");
    write!(f,
"
  -----------------------------------
                Secrets
  -----------------------------------
{}
  -----------------------------------
{}
  -----------------------------------
",header,if secrets.is_empty() { "    No secrets found.".to_string() } else { secrets })
  }
}

impl Default for Secrets {
  fn default() -> Self {
    Secrets { secrets: HashMap::new() }
  }
}

impl Secrets {
  pub fn insert(&mut self, label: &String, secret: &Secret) -> Option<Secret> {
    self.secrets.insert(label.clone(),secret.clone())
  }

  pub fn get(&mut self, label: &String) -> Option<Secret> {
    self.secrets.get(label).cloned()
  }

  pub(crate) fn delete(&mut self, label: &String) -> Option<()> {
    match self.secrets.remove(label) {
      Some(_) => Some(()),
      None    => None,
    }
  }
}
