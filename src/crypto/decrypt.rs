use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use crate::crypto::utils::utils::validate_key;

pub fn decrypt(encrypted_data: &[u8], key: &[u8]) -> Vec<u8> {
    if !validate_key(key) {
        panic!("Key must be 32 bytes long");
    }

    let cipher_key = Key::<Aes256Gcm>::from_slice(key);
    let cipher = Aes256Gcm::new(cipher_key);

    let (nonce_bytes, ciphertext) = encrypted_data.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);

    cipher
        .decrypt(nonce, ciphertext.as_ref())
        .expect("decryption failure!")
}