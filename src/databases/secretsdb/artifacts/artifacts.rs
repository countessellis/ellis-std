use std::fmt;

use crate::collections::HashMap;

use super::*;

///////////// Artifacts

#[derive(Debug, Clone)]
pub struct Artifacts {
  pub(crate) artifacts: HashMap<String,Artifact>,
}

impl fmt::Display for Artifacts {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let label_width: usize = self.artifacts.iter().map(|(label,_)| label.len()).max().unwrap_or(0);
    let format_width: usize = self.artifacts.iter().map(|(_,artifact)| artifact.format.to_string().len()).max().unwrap_or(0);
    let header: String = format!("    {:<label_width$}   {:<format_width$}","Label","Type");
    let artifacts: String = self.artifacts.iter().filter(|(label, _)| !label.starts_with('_')).map(|(label,artifact)| { format!("    {:<label_width$}   {:<format_width$}",label,artifact.format) }).collect::<Vec<String>>().join("\n");
    write!(f,
"
  -----------------------------------
              Artifacts
  -----------------------------------
{}
  -----------------------------------
{}
  -----------------------------------
",header,if artifacts.is_empty() { "    No artifacts found.".to_string() } else { artifacts })
  }
}

impl Default for Artifacts {
  fn default() -> Self {
    Artifacts { artifacts: HashMap::new() }
  }
}

impl Artifacts {
  pub(crate) fn insert(&mut self, label: &String, artifact: &Artifact) -> Option<Artifact> {
    self.artifacts.insert(label.clone(),artifact.clone())
  }

  pub(crate) fn get(&mut self, label: &String) -> Option<Artifact> {
    self.artifacts.get(label).cloned()
  }

  pub(crate) fn delete(&mut self, label: &String) -> Option<()> {
    match self.artifacts.remove(label) {
      Some(_) => Some(()),
      None    => None,
    }
  }
}

