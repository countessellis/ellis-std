use crossterm::{
  event::{self,Event,KeyCode,KeyEvent,KeyModifiers},
  terminal::{self,Clear,ClearType},
  ExecutableCommand,
};
use std::{
  io::{stdout,Write},
  time::Duration,
};

use crate::interfaces::CompletionResult;

use super::*;

///////////// CLI

impl CLI {
  pub(super) fn redraw_line(prompt: &str, buffer: &str) {
    let mut out = stdout();
    let _ = out.execute(Clear(ClearType::CurrentLine));
    print!("\r{}{}",prompt,buffer);
    let _ = out.flush();
  }

  pub(super) fn read_line(&mut self) -> Result<Option<String>,String> {
    let _raw_guard = RawModeGuard::new()?;
    match terminal::enable_raw_mode() {
      Ok(()) => {},
      Err(err) => return Err(format!("Failed to enable terminal raw mode: {}",err)),
    }
    let mut active_prompt = self.config.get("prompt");
    let mut buffer = String::new();
    let mut tab_pressed = false;
    Self::redraw_line(&active_prompt,&buffer);
    let result = loop {
      if !self.housekeeping() {
        print!("\r\n");
        let _ = stdout().flush();
        break Ok(None);
      }
      let current_prompt = self.config.get("prompt");
      if current_prompt != active_prompt {
        active_prompt = current_prompt;
        Self::redraw_line(&active_prompt,&buffer);
      }
      match event::poll(Duration::from_millis(100)) {
        Ok(true) => {},
        Ok(false) => continue,
        Err(err) => break Err(format!("Failed to poll terminal event: {}",err)),
      }
      let event = match event::read() {
        Ok(event) => event,
        Err(err) => break Err(format!("Failed to read terminal event: {}",err)),
      };
      if let Event::Key(KeyEvent { code, modifiers, .. }) = event {
        match code {
          KeyCode::Tab => { tab_pressed = self.complete_input(&active_prompt, &mut buffer, tab_pressed); },
          KeyCode::Enter => {
            print!("\r\n");
            let _ = stdout().flush();
            break Ok(Some(buffer));
          },
          KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
            print!("\r\n");
            let _ = stdout().flush();
            crate::protocol::trigger_shutdown();
            break Ok(None);
          },
          KeyCode::Up => {
            tab_pressed = false;
            if let Some(entry) = self.history.prev() {
              buffer = entry.clone();
              Self::redraw_line(&active_prompt, &buffer);
            }
          },
          KeyCode::Down => {
            tab_pressed = false;
            match self.history.next() {
              Some(entry) => {
                buffer = entry.clone();
                Self::redraw_line(&active_prompt,&buffer);
              },
              None => {
                buffer.clear();
                Self::redraw_line(&active_prompt,&buffer);
              },
            }
          },
          KeyCode::Backspace => {
            tab_pressed = false;
            if !buffer.is_empty() {
              buffer.pop();
              Self::redraw_line(&active_prompt,&buffer);
            }
          },
          KeyCode::Char(c) => {
            tab_pressed = false;
            buffer.push(c);
            print!("{}",c);
            let _ = stdout().flush();
          },
          _ => tab_pressed = false,
        }
      }
    };
    let _ = terminal::disable_raw_mode();
    result
  }

  fn complete_input(&self, prompt: &str, buffer: &mut String, show_candidates: bool) -> bool {
    match self.dictionary.complete(buffer) {
      CompletionResult::Updated(new_buffer) => {
        *buffer = new_buffer;
        Self::redraw_line(prompt,buffer);
        false
      },
      CompletionResult::Candidates(list) => {
        if show_candidates {
          print!("\r\n{}\r\n",list.join("  "));
          Self::redraw_line(prompt,buffer);
        }
        true
      },
      CompletionResult::None => false,
    }
  }
}

///////////// RawModeGuard

struct RawModeGuard;

impl RawModeGuard {
  fn new() -> Result<Self, String> {
    terminal::enable_raw_mode()
      .map(|()| Self)
      .map_err(|err| format!("Failed to enable terminal raw mode: {}", err))
  }
}

impl Drop for RawModeGuard {
  fn drop(&mut self) {
    let _ = terminal::disable_raw_mode();
  }
}
