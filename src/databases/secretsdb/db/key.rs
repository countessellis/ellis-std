use openssl::{
  error::ErrorStack,
  hash::MessageDigest,
  pkcs5::pbkdf2_hmac,
  rand::rand_bytes,
  symm::{Cipher,decrypt_aead,encrypt_aead},
};
use zeroize::Zeroizing;

use super::*;

///////////// SecretsDB

impl SecretsDB {
  pub(super) fn wrap_key(&self, aes_key: &[u8; AES_256_KEY_LEN]) -> Result<[u8;WRAPPED_LEN],String> {
    let Some((salt, kek)) = &self.kek else {
      return Err("Vault is locked".to_string());
    };
    let mut nonce = [0u8;NONCE_LEN];
    rand_bytes(&mut nonce).map_err(|e| format!("Failed to generate wrap nonce: {e}"))?;
    let mut tag = [0u8;TAG_LEN];
    let ciphertext = encrypt_aead(Cipher::aes_256_gcm(),&**kek,Some(&nonce),&[],aes_key,&mut tag).map_err(|err| format!("Failed to wrap key: {}",err))?;
    let mut out = [0u8; WRAPPED_LEN];
    out[..SALT_LEN].copy_from_slice(salt);
    out[SALT_LEN..SALT_LEN+NONCE_LEN].copy_from_slice(&nonce);
    out[SALT_LEN+NONCE_LEN..SALT_LEN+NONCE_LEN+TAG_LEN].copy_from_slice(&tag);
    out[SALT_LEN+NONCE_LEN+TAG_LEN..].copy_from_slice(&ciphertext);
    Ok(out)
  }

  pub(super) fn unwrap_key(wrapped: &[u8; WRAPPED_LEN],passphrase: &PassphraseSecret) -> Result<(Zeroizing<[u8; AES_256_KEY_LEN]>, ([u8; SALT_LEN], Zeroizing<[u8; AES_256_KEY_LEN]>)), ErrorStack> {
    let mut salt = [0u8;SALT_LEN];
    salt.copy_from_slice(&wrapped[..SALT_LEN]);
    let nonce = &wrapped[SALT_LEN..SALT_LEN+NONCE_LEN];
    let tag = &wrapped[SALT_LEN + NONCE_LEN..SALT_LEN+NONCE_LEN+TAG_LEN];
    let ciphertext = &wrapped[SALT_LEN+NONCE_LEN+TAG_LEN..];
    let mut kek = Zeroizing::new([0u8;AES_256_KEY_LEN]);
    pbkdf2_hmac(passphrase.expose().as_bytes(),&salt,ITERATIONS,MessageDigest::sha256(),&mut *kek)?;
    let plaintext = decrypt_aead(Cipher::aes_256_gcm(),&*kek,Some(nonce),&[],ciphertext,tag)?;
    let mut key = Zeroizing::new([0u8; AES_256_KEY_LEN]);
    key.copy_from_slice(&plaintext);
    Ok((key, (salt, kek)))
  }

  pub(super) fn derive_kek(passphrase: &PassphraseSecret, salt: &[u8;SALT_LEN]) -> Result<Zeroizing<[u8;AES_256_KEY_LEN]>,String> {
    let mut kek = Zeroizing::new([0u8;AES_256_KEY_LEN]);
    pbkdf2_hmac(passphrase.expose().as_bytes(),salt,ITERATIONS,MessageDigest::sha256(),&mut *kek).map_err(|err| format!("Failed to derive KEK: {}", err))?;
    Ok(kek)
  }
}

