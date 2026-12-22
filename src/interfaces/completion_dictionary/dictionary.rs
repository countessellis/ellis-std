use crate::collections::{BTreeMap,BTreeSet};

use super::defaults::*;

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

  pub fn matches(&self, completed_tokens: &[&str], partial: &str) -> Vec<String> {
    let mut active_nodes: Vec<&CompletionDictionary> = vec![self];
    for &token in completed_tokens {
      let mut next_nodes = Vec::new();
      for node in active_nodes {
        if let Some(exact) = node.children.get(token) { next_nodes.push(exact); }
        if let Some(wild) = node.children.get(WILDCARD) { next_nodes.push(wild); }
      }
      if next_nodes.is_empty() { return Vec::new(); }
      active_nodes = next_nodes;
    }
    let mut results = BTreeSet::new();
    for node in active_nodes {
      for (key, _) in node.children.range(partial.to_string()..) {
        if !key.starts_with(partial) { break; }
        if key != WILDCARD { results.insert(key.clone()); }
      }
    }
    results.into_iter().collect()
  }

  fn common_prefix(matches: &[String]) -> String {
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
