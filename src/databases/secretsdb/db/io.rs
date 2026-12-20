use chrono::Utc;
use openssl::{
  rand::rand_bytes,
  symm::{Cipher,decrypt_aead,encrypt_aead},
};
use secrecy::{ExposeSecret,SecretSlice};
use std::{
  fmt::Write,
  fs,
  fs::File,
  io::{Cursor,Read,Write as _},
};
use tar::{Archive,Builder,Header};
use zeroize::Zeroizing;
use zstd::{Encoder,stream::read::Decoder};

use super::file_def::*;
use super::*;

///////////// SecretsDB

impl SecretsDB {
  pub fn load(config: &SecretsDBConfig) -> Result<Self,String> {
    log::info!("Attempting to load vault from {}.",config.path);
    let archive_file = match fs::read(&config.path) {
      Ok(archive_file) => archive_file,
      Err(err) => return Err(format!("Unable to load archive file from {}: {}",config.path,err)),
    };
    let mut cursor = Cursor::new(archive_file);
    let mut header_buf = [0u8;BIER_HEADER_LEN];
    if let Err(err) = cursor.read_exact(&mut header_buf) {
      return Err(format!("Failed to read archive header (file truncated or empty): {}", err));
    }
    let _ = match BierHeader::from_bytes(&header_buf) {
      Ok(header) => header,
      Err(err) => return Err(format!("Incorrect archive file header: {}",err)),
    };
    let decompressor = match Decoder::new(cursor) {
      Ok(decompressor) => decompressor,
      Err(err) => return Err(format!("Decompression failed for vault: {}",err)),
    };
    let mut vault    = Archive::new(decompressor);
    let mut vault_key  = Vec::new();
    let mut vault_file = Vec::new();
    let vault_entries = match vault.entries() {
      Ok(vault_entries) => vault_entries,
      Err(err) => return Err(format!("Failed to read entries from vault file, skipping load: {}",err)),
    };
    for entry in vault_entries {
      let mut entry = match entry {
        Ok(entry) => entry,
        Err(err) => return Err(format!("Unable to get entry, vault corrupt: {}",err)),
      };
      let path = match entry.path() {
        Ok(path) => path,
        Err(err) => return Err(format!("Unable to get path, vault corrupt: {}",err)),
      };
      let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
      match filename {
        "vault_key" => {
          if let Err(err) = entry.read_to_end(&mut vault_key) {
            return Err(format!("Failed to read vault_key from vault: {}", err));
          }
        },
        "vault_file" => {
          if let Err(err) = entry.read_to_end(&mut vault_file) {
            return Err(format!("Failed to read vault_file from vault: {}", err));
          }
        },
        _ => {},
      }
    }
    let Some((nonce_bytes,encrypted_key)) = vault_key.split_first_chunk::<NONCE_LEN>() else {
      return Err("Vault key file corrupt or truncated (missing nonce)".to_string());
    };
    let encrypted_aes_key: &[u8; WRAPPED_LEN] = match encrypted_key.try_into() {
      Ok(encrypted_aes_key) => encrypted_aes_key,
      Err(_) => return Err(format!("Invalid wrapped key size: expected {} bytes, got {}",WRAPPED_LEN,encrypted_key.len())),
    };
    let (aes_key,kek) = match Self::unwrap_key(encrypted_aes_key,&config.passphrase) {
      Ok(unwrapped) => unwrapped,
      Err(err)      => return Err(format!("Failed to unwrap key: {}", err)),
    };
    let Some((ciphertext, tag)) = vault_file.split_last_chunk::<16>() else {
      return Err("Vault file corrupt or truncated (missing GCM tag)".to_string());
    };
    let bytes = match decrypt_aead(Cipher::aes_256_gcm(),&*aes_key,Some(nonce_bytes),&[],ciphertext,tag) {
      Ok(bytes) => bytes,
      Err(err) => return Err(format!("Decryption failed (Tampering or file corruption detected): {:?}", err)),
    };
    drop(aes_key);
    let cursor = Cursor::new(bytes);
    let decompressor = match Decoder::new(cursor) {
      Ok(decompressor) => decompressor,
      Err(err) => return Err(format!("ZSTD decompression failed for vault: {}",err)),
    };
    let mut archive              = Archive::new(decompressor);
    let mut secrets_file         = Vec::new();
    let mut secrets:   Secrets   = Default::default();
    let mut artifacts: Artifacts = Default::default();
    let entries = match archive.entries() {
      Ok(entries) => entries,
      Err(err) => return Err(format!("Failed to read entries from archive: {}", err)),
    };
    for entry in entries {
      let mut entry = match entry {
        Ok(entry) => entry,
        Err(err) => return Err(format!("Unable to get entry, archive corrupt: {}",err)),
      };
      let filename = match entry.path() {
        Ok(path) => path.file_name().and_then(|path| path.to_str()).unwrap_or("").to_string(),
        Err(err) => return Err(format!("Unable to get path, vault corrupt: {}", err)),
      };
      match filename.as_str() {
        "_secrets"   => if let Err(err) = entry.read_to_end(&mut secrets_file) {
          return Err(format!("Failed to read secrets from vault: {}",err));
        },
        "" => continue,
        _ => {
          let mut artifact_item = Vec::new();
          if let Err(err) = entry.read_to_end(&mut artifact_item) {
            return Err(format!("Failed to read artifact '{}' from vault: {}",filename,err));
          }
          let Some((format_bytes,artifact)) = artifact_item.split_first_chunk::<2>() else { continue; };
          let format: ArtifactFormat = match ArtifactFormat::try_from(u16::from_be_bytes(*format_bytes)) {
            Ok(format) => format,
            Err(_) => ArtifactFormat::Data,
          };
          artifacts.insert(&filename,&Artifact { format: format, artifact: SecretSlice::from(artifact.to_vec())});
        },
      }
    }
    let entries = match str::from_utf8(&secrets_file) {
      Ok(content) => content,
      Err(err) => return Err(format!("Failed to parse decrypted data to valid UTF-8 string, skipping load: {}", err)),
    };
    for entry in entries.lines() {
      if entry.trim().is_empty() {
        continue;
      }
      let parts: Vec<&str> = entry.split(",").collect();
      if parts.len() < 3 {
        log::warn!("Failed to extract creds, expected three arguments, recieved {}, skipping line",parts.len());
        continue;
      }
      secrets.insert(&parts[0].to_string(),&Secret::new(&parts[1].to_string(),&parts[2].to_string()));
      log::debug!("Added new creds from vault file: {}",parts[0]);
    }
    #[cfg(feature = "cert-auth")]
    let ca: CA = {
      let ca_cert = match artifacts.get(&"_ca_cert".to_string()) {
        Some(artifact) => match artifact.decode() {
          Ok(DecodedArtifact::X509(cert)) => Some(cert),
          Ok(_) => return Err("Invalid artifact format for _ca_cert: expected X509".to_string()),
          Err(err) => return Err(format!("Failed to decode _ca_cert: {}", err)),
        },
        None => None,
      };
      let ca_key = match artifacts.get(&"_ca_key".to_string()) {
        Some(artifact) => match artifact.decode() {
          Ok(DecodedArtifact::Rsa(key)) => Some(key),
          Ok(_) => return Err("Invalid artifact format for _ca_key: expected Rsa".to_string()),
          Err(err) => return Err(format!("Failed to decode _ca_key: {}", err)),
        },
        None => None,
      };
      match CA::from_secrets(ca_cert, ca_key) {
        Ok(ca) => ca,
        Err(err) => return Err(format!("Failed to restore CA from vault: {}", err)),
      }
    };
    Ok(Self {
      config:    config.clone(),
      pending:   false,
      last_save: Utc::now().timestamp_millis() as u64,
      secrets:   secrets,
      artifacts: artifacts,
      kek:       Some(kek),
      #[cfg(feature = "cert-auth")]
      ca:        ca,
    })
  }

  pub fn save(&self) {
    log::info!("Creating or updating vault file {}.",self.config.path);
    let mut secrets = Zeroizing::new(String::new());
    for (label,secret) in &self.secrets.secrets {
      log::debug!("Adding {} to vault file.",label);
      let _ = writeln!(*secrets,"{},{},{}",label,secret.key,secret.value.expose_secret());
    }
    let encoder = match Encoder::new(Vec::new(),15) {
      Ok(encoder) => encoder,
      Err(err) => {
        log::warn!("Failed to initialize zstd encoder, skipping save: {}", err);
        return;
      }
    };
    let mut archive = Builder::new(encoder);
    let mut secret_header = Header::new_gnu();
    secret_header.set_size(secrets.len() as u64);
    secret_header.set_mode(0o600);
    secret_header.set_cksum();
    if let Err(err) = archive.append_data(&mut secret_header,"_secrets",secrets.as_bytes()) {
      log::warn!("Failed to write secrets to archive: {}", err);
      return;
    }
    drop(secrets);
    for (label,artifact) in &self.artifacts.artifacts {
      log::debug!("Adding artifact {} to archive.", label);
      let format_bytes = artifact.format.encode().to_be_bytes();
      let bytes = artifact.artifact.expose_secret();
      let total_size = (format_bytes.len()+bytes.len()) as u64;
      let mut header = Header::new_gnu();
      header.set_size(total_size);
      header.set_mode(0o600);
      header.set_cksum();
      let mut reader = format_bytes.as_slice().chain(bytes);
      if let Err(err) = archive.append_data(&mut header,&label,&mut reader) {
        log::warn!("Failed to write artifact '{}' to archive: {}",label,err);
        return;
      }
    }
    let encoder = match archive.into_inner() {
      Ok(encoder) => encoder,
      Err(err) => {
        log::warn!("Failed to finalize archive: {}", err);
        return;
      }
    };
    let bytes = match encoder.finish() {
      Ok(bytes) => Zeroizing::new(bytes),
      Err(err) => {
        log::warn!("Failed to finalize compression: {}", err);
        return;
      }
    };
    let mut aes_key = Zeroizing::new([0u8;AES_256_KEY_LEN]);
    if let Err(err) = rand_bytes(&mut *aes_key) {
      log::warn!("Failed to generate key: {}", err);
      return;
    }
    let mut nonce = [0u8;NONCE_LEN];
    if let Err(err) = rand_bytes(&mut nonce) {
      log::warn!("Failed to generate nonce: {}", err);
      return;
    }
    let mut tag = [0u8;16];
    let encrypted = match encrypt_aead(Cipher::aes_256_gcm(),&*aes_key,Some(&nonce),&[],&bytes,&mut tag) {
      Ok(mut payload) => {
        payload.extend_from_slice(&tag);
        payload
      }
      Err(err) => {
        log::warn!("Encryption failed: {:?}", err);
        return;
      }
    };
    drop(bytes);
    let encrypted_aes_key = match self.wrap_key(&aes_key) {
      Ok(encrypted) => encrypted,
      Err(err) => {
        log::warn!("Failed to wrap key: {}", err);
        return;
      }
    };
    drop(aes_key);
    let mut key = [0u8;NONCE_LEN+WRAPPED_LEN];
    key[..NONCE_LEN].copy_from_slice(&nonce);
    key[NONCE_LEN..].copy_from_slice(&encrypted_aes_key);
    let mut archive_file = match File::create(&self.config.path) {
      Ok(archive_file) => archive_file,
      Err(err) => {
        log::warn!("Failed to save archive: {}", err);
        return;
      }
    };
    let header = BierHeader::new();
    if let Err(err) = archive_file.write_all(&header.to_bytes()) {
      log::warn!("Failed to write archive header: {}", err);
      return;
    }
    let compressor = match Encoder::new(archive_file,15) {
      Ok(encoder) => encoder.auto_finish(),
      Err(err) => {
        log::warn!("Failed to initialize encoder: {}", err);
        return;
      }
    };
    let mut tar_builder = Builder::new(compressor);
    let mut key_header = Header::new_gnu();
    key_header.set_size(key.len() as u64);
    key_header.set_mode(0o600);
    key_header.set_cksum();
    if let Err(err) = tar_builder.append_data(&mut key_header,"vault_key",key.as_slice()) {
      log::warn!("Failed to write key to TAR, skipping save: {}",err);
      return;
    }
    let mut data_header = Header::new_gnu();
    data_header.set_size(encrypted.len() as u64);
    data_header.set_mode(0o600);
    data_header.set_cksum();
    if let Err(err) = tar_builder.append_data(&mut data_header,"vault_file",encrypted.as_slice()) {
      log::warn!("Failed to write archive: {}",err);
      return;
    }
    if let Err(err) = tar_builder.finish() {
      log::warn!("Failed to finalize archive: {}",err);
      return;
    }
  }
}
