use crate::interfaces::CompletionDictionary;

///////////// CLIConfig

#[derive(Clone,Debug)]
pub struct CLIConfig {
  pub prompt: String,
  pub intro:  String,
  pub syntax: CompletionDictionary,
}

