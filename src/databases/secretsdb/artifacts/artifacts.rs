use crate::collections::HashMap;

use super::*;

///////////// Artifacts

#[derive(Debug, Clone)]
pub struct Artifacts {
  pub(crate) artifacts: HashMap<String,Artifact>,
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
}

