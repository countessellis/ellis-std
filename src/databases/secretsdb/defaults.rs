#![allow(dead_code)]

pub const BIER_MAGIC: [u8; 4] = *b"BIER";
pub const BIER_VERSION: u16 = 1;
pub const BIER_HEADER_LEN: usize = 6;


pub(super) const DEFAULT_KEY_SIZE: u32 = 8192;
pub(super) const DEFAULT_CA_VALID: u32 = 3650;

pub(super) const AES_256_KEY_LEN: usize = 32;
pub(super) const SALT_LEN:        usize = 16;
pub(super) const NONCE_LEN:       usize = 12;
pub(super) const TAG_LEN:         usize = 16;
pub(super) const ITERATIONS:      usize = 600_000;
pub(super) const WRAPPED_LEN:     usize = SALT_LEN+NONCE_LEN+TAG_LEN+AES_256_KEY_LEN;
pub(super) const MIN_SAVE:        u64   = 60_000;

