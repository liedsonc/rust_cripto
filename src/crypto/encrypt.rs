use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};

use rand_core::{OsRng, RngCore};
use crate::crypto::utils::utils::validate_key;

// receives an image in binary and a key and returns encrypted bytes (nonce + ciphertext)
pub fn encrypt (data: Vec<u8>, key: Vec<u8>) -> Vec<u8> {
    if !validate_key(&key) {
        panic!("Key must be 32 bytes long");
    }

    let cipher_key = Key::<Aes256Gcm>::from_slice(key.as_slice());
    let cipher = Aes256Gcm::new(cipher_key);

    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let mut ciphertext = cipher
        .encrypt(nonce, data.as_ref())
        .expect("encryption failure!");

    // Prefix nonce so ciphertext can be decrypted later.
    let mut output = nonce_bytes.to_vec();
    output.append(&mut ciphertext);
    output
}