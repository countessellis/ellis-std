use std::{
  env,
  fs,
  io::{stdin,stdout,Write},
  path::Path,
};
use url::Url;

use crate::consts::*;
use crate::collections::Fields;

pub fn bin_name(default: &str) -> String {
  match env::current_exe() {
    Ok(path) => {
       let path = path.as_path();
       match path.file_name() {
         Some(file_name) => match file_name.to_str() {
           Some(file_name) => return file_name.to_string(),
           None => {},
         },
         None => {},
       }
    },
    Err(_) => {},
  }
  default.to_string()
}

pub fn build_abs_url(source: &Url, link: &String) -> String {
  let scheme: &str = if link.contains("://") {
    let parts: Vec<&str> = link.split(":").collect();
    parts[0]
  } else { source.scheme() };
  let host: &str = if link.contains("//") {
    let parts: Vec<&str> = link.split("/").collect();
    parts[2]
  } else { source.host_str().unwrap() };
  let path: &str = if link.contains("//") {
    let parts: Vec<&str> = link.split("/").collect();
    &parts[3..].join("/")
  } else {
    link
  };
  format!("{}://{}/{}",scheme,host,path)
}

pub fn build_path(path: &String, prefix: &String) -> String {
  let prefix: String = prefix.strip_suffix('/').unwrap_or(prefix).to_string();
  let mut parts: Vec<&str> = path.split("/").collect();
  if !prefix.is_empty() {
    parts.reverse();
    parts.push(prefix.as_str());
    parts.reverse();
  }
  let directory: String = parts[..parts.len()-1].join("/");
  let file: String = parts[parts.len()-1].to_string();
  if directory.is_empty() {
    file.clone()
  } else {
    match fs::exists(&directory) {
      Ok(true) => directory+"/"+&file,
      Ok(false) => {
        match fs::create_dir_all(&directory) {
          Ok(()) => directory+"/"+&file,
          Err(_) => path.clone(),
        }
      },
      Err(_) => path.clone(),
    }
  }
}

pub fn date_as_string() -> String {
  chrono::Utc::now().format("%Y-%m-%d").to_string().to_uppercase()
}

pub fn get_article(text: &str) -> &'static str {
  let clean = text.trim();
  if clean.is_empty() { return "a" }
  let lower = clean.to_lowercase();
  if lower.starts_with("uni") || lower.starts_with("use") || lower.starts_with("euro") || lower.starts_with("util") || lower.starts_with("ukr") || lower.starts_with("uga") || lower.starts_with("one") || lower.starts_with('1') { return "a" }
  if lower.starts_with("hour") || lower.starts_with("honor") || lower.starts_with("honest") || lower.starts_with('8') || lower.starts_with("11") { return "an" }
  if let Some(first_char) = lower.chars().next() {
    match first_char {
      'a' | 'e' | 'i' | 'o' | 'u' => "an",
      _ => "a",
    }
  } else {
    "a"
  }
}

pub fn is_image(file: &String) -> Option<String> {
  let path = Path::new(file);
  match path.extension() {
    Some(extension) => {
      match extension.to_str() {
        Some(extension) => {
          match IMAGE_EXTENSIONS.contains(&extension.to_string().as_str()) {
            true  => Some(file.clone()),
            false => None,
          }
        },
        None => None,
      }
    },
    None => None,
  }
} 


pub fn prompt(prompt: String, default: String) -> String {
  print!("{} ",prompt);
  stdout().flush().ok();
  let mut response = String::new();
  let _ = stdin().read_line(&mut response);
  if response.trim().is_empty() { response = default };
  response.trim_end().to_string()
}

pub fn render(template: &str, fields: &Fields) -> String {
  let mut prompt: String = template.to_string();
  for (key,value) in &fields.fields {
    prompt = prompt.replace(&format!("{{{{{}}}}}",key.to_uppercase()),&value.trim());
  }
  prompt
}

pub fn string_to_hex(input: &String) -> u32 {
  let mut output: u32 = 0;
  let mut place: u32 = input.len() as u32;
  for c in input.chars() {
    match c.to_digit(16) {
      Some(n) => {
        output += n*16_u32.pow(place-1);
        place -= 1;
      },
      None    => {},
    };
  }
  output
}

pub fn uppercase_first(s: &str) -> String {
  let mut chars = s.chars();
  match chars.next() {
    None => String::new(),
    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
  }
}   

