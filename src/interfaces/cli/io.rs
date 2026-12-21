use crossterm::{
  event::{self,Event,KeyCode,KeyEvent,KeyModifiers},
  terminal::{self,Clear,ClearType},
  ExecutableCommand,
};
use std::{
  io::{stdout,Write},
};

use super::*;

///////////// CLI

impl CLI {
  pub(super) fn redraw_line(prompt: &str, buffer: &str) {
    let mut out = stdout();
    let _ = out.execute(Clear(ClearType::CurrentLine));
    print!("\r{}{}",prompt,buffer);
    let _ = out.flush();
  }

  pub(super) fn read_line(&mut self, prompt: &str) -> Result<String, String> {
    match terminal::enable_raw_mode() {
      Ok(()) => {},
      Err(err) => return Err(format!("Failed to enable terminal raw mode: {}", err)),
    }
    let mut buffer = String::new();
    Self::redraw_line(prompt,&buffer);
    let result = loop {
      let event = match event::read() {
        Ok(event) => event,
        Err(err) => break Err(format!("Failed to read terminal event: {}", err)),
      };
      if let Event::Key(KeyEvent { code, modifiers, .. }) = event {
        match code {
          KeyCode::Enter => {
            print!("\r\n");
            let _ = stdout().flush();
            break Ok(buffer);
          },
          KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
            print!("\r\n");
            let _ = stdout().flush();
            break Ok("exit".to_string());
          },
          KeyCode::Up => {
            match self.history.prev() {
              Some(entry) => {
                buffer = entry.clone();
                Self::redraw_line(prompt, &buffer);
              },
              None => {},
            }
          },
          KeyCode::Down => {
            match self.history.next() {
              Some(entry) => {
                buffer = entry.clone();
                Self::redraw_line(prompt,&buffer);
              },
              None => {
                buffer.clear();
                Self::redraw_line(prompt,&buffer);
              },
            }
          },
          KeyCode::Backspace => {
            if !buffer.is_empty() {
              buffer.pop();
              Self::redraw_line(prompt,&buffer);
            }
          },
          KeyCode::Char(c) => {
            buffer.push(c);
            print!("{}",c);
            let _ = stdout().flush();
          },
          _ => {},
        }
      }
    };
    let _ = terminal::disable_raw_mode();
    result
  }
}
