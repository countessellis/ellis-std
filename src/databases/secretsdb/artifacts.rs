use crate::collections::HashMap;

///////////// ArtifactFormat

#[derive(Debug, Clone)]
pub enum ArtifactFormat {
  Data,
  Text,
  X509,
  Aes,
  Rsa,
}

impl TryFrom<u16> for ArtifactFormat {
  type Error = ();
  fn try_from(value: u16) -> Result<Self, Self::Error> {
    match value {
      1  => Ok(Self::Data),
      2  => Ok(Self::Text),
      3  => Ok(Self::X509),
      4  => Ok(Self::Aes),
      5  => Ok(Self::Rsa),
      _  => Ok(Self::Data),
    }
  }
}

impl ArtifactFormat {
  pub fn encode(&self) -> u16 {
    match self {
      Self::Data => 1,
      Self::Text => 2,
      Self::X509 => 3,
      Self::Aes  => 4,
      Self::Rsa  => 5,
    }
  }
}

///////////// Artifact

#[derive(Debug, Clone)]
pub struct Artifact {
  pub format:   ArtifactFormat,
  pub artifact: Vec<u8>,
}

///////////// Artifacts

#[derive(Debug, Clone)]
pub struct Artifacts {
  pub(super) artifacts: HashMap<String,Artifact>,
}

impl Default for Artifacts {
  fn default() -> Self {
    Artifacts { artifacts: HashMap::new() }
  }
}

impl Artifacts {
  pub(super) fn insert(&mut self, label: &String, format: &ArtifactFormat, artifact: &Vec<u8>) -> Option<Artifact> {
    let artifact: Artifact = Artifact { format: format.clone(), artifact: artifact.clone() };
    self.artifacts.insert(label.clone(),artifact)
  }

  pub(super) fn get(&mut self, label: &String) -> Option<Artifact> {
    self.artifacts.get(label).cloned()
  }
}

