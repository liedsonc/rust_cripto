#[path = ".crypto/encrypt.rs"]

use test::*;

#[test]
fn test_encrypt_image() {
    let data = vec![1, 2, 3, 4, 5];
    let key = vec![1; 32];
    let encrypted = encrypt_image(data.clone(), key);
    assert_eq!(encrypted, vec![0, 3, 2, 5, 4]);
}   