use rust_crypto::crypto::encrypt::encrypt;
use rust_crypto::crypto::decrypt::decrypt;
use rust_crypto::crypto::utils::utils::validate_key;

#[test]
fn test_validate_key() {
    let valid_key = vec![1; 32];
    let invalid_key = vec![1; 31];
    assert!(validate_key(&valid_key));
    assert!(!validate_key(&invalid_key));
}

#[test]
fn test_encrypt() {
    let data = vec![1, 2, 3, 4, 5];
    let key = vec![7; 32];
    println!("Data: {:?}", data);
    println!("Key: {:?}", key);

    let encrypted = encrypt(data.clone(), key.clone());
    println!("Encrypted: {:?}", encrypted);
    assert_ne!(encrypted, data);
    assert!(encrypted.len() > 12);

    let decrypted = decrypt(&encrypted, &key);
    println!("Decrypted: {:?}", decrypted);
    assert_eq!(decrypted, data);
}

#[test]
#[should_panic(expected = "Key must be 32 bytes long")]
fn test_encrypt_invalid_key() {
    let data = vec![1, 2, 3, 4, 5];
    let key = vec![1; 31];
    encrypt(data, key);
}


