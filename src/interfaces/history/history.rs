use crate::collections::Table;

///////////// History

#[derive(Clone,Debug)]
pub struct History {
  pub active: u64,
  pub inputs: Table<String>,
}
 
impl History {
  pub fn new() -> Self {
    Self {
      active: 0,
      inputs: Table::new(),
    }
  }

  pub fn clear(&mut self) {
    self.inputs.clear();
  }

  pub fn insert(&mut self, value: &String) {
    let index: u64 = self.inputs.next();
    self.inputs.insert(index,value.clone());
    self.active = index + 1;
  }

  pub fn inputs(&mut self) -> Vec<&String> {
    self.inputs.values().collect()
  }

  pub fn prev(&mut self) -> Option<&String> {
    for key in self.inputs.keys().rev() {
      if key < self.active {
        self.active = key;
        break;
      }
    }
    self.inputs.get(self.active)
  }

  pub fn next(&mut self) -> Option<&String> {
    let mut max_key: Option<u64> = None;
    for key in self.inputs.keys() {
      max_key = Some(key);
      if key > self.active {
        self.active = key;
        return self.inputs.get(self.active);
      }
    }
    match max_key {
      Some(max) => self.active = max + 1,
      None => self.active = 0,
    }
    None
  }
}
