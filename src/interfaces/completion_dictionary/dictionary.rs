use crate::collections::BTreeMap;

///////////// CompletionDictionary

#[derive(Clone, Debug, Default)]
pub struct CompletionDictionary {
  children: BTreeMap<String, CompletionDictionary>,
}

impl CompletionDictionary {
  pub fn new(phrases: &[&str]) -> Self {
    let mut root = Self::default();
    for phrase in phrases {
      root.insert(&phrase.to_string());
    }
    root
  }

  pub fn insert(&mut self, phrase: &str) {
    let tokens: Vec<&str> = phrase.split_whitespace().collect();
    if !tokens.is_empty() {
      self.insert_tokens(&tokens);
    }
  }

  pub fn insert_tokens(&mut self, tokens: &[&str]) {
    if let Some((&first, rest)) = tokens.split_first() {
      let child = self.children.entry(first.to_string()).or_default();
      child.insert_tokens(rest);
    }
  }

  pub fn clear(&mut self) {
    self.children.clear();
  }

  pub fn matches(&self, completed_tokens: &[&str], partial: &str) -> Vec<&String> {
    let mut node = self;
    for &token in completed_tokens {
      match node.children.get(token) {
        Some(next) => node = next,
        None => return Vec::new(),
      }
    }
    node.children.range(partial.to_string()..).map(|(key,_)| key).take_while(|key| key.starts_with(partial)).collect()
  }

  fn common_prefix(matches: &[&String]) -> String {
    let first = match matches.first() {
      Some(s) => s.as_str(),
      None => return String::new(),
    };
    let mut prefix_len = first.len();
    for item in &matches[1..] {
      prefix_len = first.char_indices().zip(item.chars()).take_while(|((_,a),b)|a==b).last().map(|((idx,ch),_)|idx+ch.len_utf8()).unwrap_or(0).min(prefix_len);
    }
    first[..prefix_len].to_string()
  }

  pub fn complete(&self, input: &str) -> CompletionResult {
    let (head,partial) = match input.rfind(' ') {
      Some(idx) => (&input[..=idx],&input[idx + 1..]),
      None => ("",input),
    };
    let completed_tokens: Vec<&str> = head.split_whitespace().collect();
    let matches = self.matches(&completed_tokens,partial);
    if matches.is_empty() {
      return CompletionResult::None;
    }
    if matches.len() == 1 {
      return CompletionResult::Updated(format!("{}{} ",head,matches[0]));
    }
    let prefix = Self::common_prefix(&matches);
    if prefix.len() > partial.len() {
      return CompletionResult::Updated(format!("{}{}",head,prefix));
    }
    let candidates = matches.iter().map(|s| (*s).clone()).collect();
    CompletionResult::Candidates(candidates)
  }
}

///////////// CompletionResult

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompletionResult {
  None,
  Updated(String),
  Candidates(Vec<String>),
}
