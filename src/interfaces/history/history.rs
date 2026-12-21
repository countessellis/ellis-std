use crate::collections::Table;

///////////// History

#[derive(Clone)]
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
    self.active = self.inputs.next();
    self.inputs.insert(self.active,value.clone());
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
    for key in self.inputs.keys() {
      if key > self.active {
        self.active = key;
        break;
      }
    }
    self.inputs.get(self.active)
  }
}
