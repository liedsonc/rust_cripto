

// recives a image in binary and a key and returns the encrypted image in binary
pub fn encrypt_image(data: Vec<u8>, key: Vec<u8>) -> Vec<u8> {

    assert!(validate_key(&key), "Key must be 32 bytes long");


    data.iter()
        .zip(key.iter().cycle())
        .map(|(d, k)| d ^ k)
        .collect()
}


pub fn validate_key(key: &Vec<u8>) -> bool {
    key.len() == 32;
}

mod tests {
    use super::*;

    #[test]
    fn test_validate_key() {
        let valid_key = vec![1; 32];
        let invalid_key = vec![1; 31];
        assert!(validate_key(&valid_key));
        assert!(!validate_key(&invalid_key));
    }

    #[test]
    fn test_encrypt_image() {
        let data = vec![1, 2, 3, 4, 5];
        let key = vec![1; 32];
        let encrypted = encrypt_image(data.clone(), key);
        assert_eq!(encrypted, vec![0, 3, 2, 5, 4]);
    }

    #[test]
    #[should_panic(expected = "Key must be 32 bytes long")]
    fn test_encrypt_image_invalid_key() {
        let data = vec![1, 2, 3, 4, 5];
        let key = vec![1; 31]; // Invalid key length
        encrypt_image(data, key);
    }
}