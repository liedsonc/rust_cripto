# 🔐 Rust Crypto - The Way to Encrypt Stuff

Welcome to **Rust Crypto**, where cryptography meets relaxation! No need to stress about security—we've got you covered with some smooth AES-256-GCM encryption that just *works*.

## What's This All About? 🤔

Think of this project as your trusty sidekick for encrypting and decrypting data without breaking a sweat. Built with Rust and powered by the battle-tested `aes-gcm` library, it's like having a vault in your code.

### The Vibe ✨
- **Secure**: Uses AES-256-GCM (that's high-grade encryption, folks)
- **Simple**: Just pass your data and a 32-byte key. Done. ✅
- **Tested**: All functions come with tests that actually pass (shocking, I know)
- **Relaxed**: No weird edge cases. No surprises. Just encryption.

## Quick Start 🚀

### What You Need
- A key that's exactly **32 bytes** long (no more, no less—we're picky)
- Some data you want to encrypt
- A little bit of faith in cryptography

### Basic Usage

```rust
use rust_crypto::crypto::encrypt::encrypt;
use rust_crypto::crypto::decrypt::decrypt;

// Your data (could be anything)
let data = vec![1, 2, 3, 4, 5];

// Your secret 32-byte key
let key = vec![7; 32];

// Encrypt it! (returns nonce + ciphertext)
let encrypted = encrypt(data.clone(), key.clone());

// Decrypt it! (and get your data back)
let decrypted = decrypt(&encrypted, &key);

assert_eq!(decrypted, data); // Boom. Perfect.
```

## How It Works 🔧

### `encrypt(data: Vec<u8>, key: Vec<u8>) -> Vec<u8>`
Takes your precious data and a 32-byte key, then:
1. Validates the key (gotta be 32 bytes, friend)
2. Generates a random 12-byte nonce
3. Encrypts the data with AES-256-GCM
4. Returns the nonce + ciphertext bundled together

The nonce is prepended so you can decrypt later without thinking about it. We handle that for you.

### `decrypt(encrypted_data: &[u8], key: &[u8]) -> Vec<u8>`
Takes the encrypted stuff and your key, then:
1. Validates the key (we're consistent like that)
2. Extracts the nonce from the beginning
3. Decrypts the rest with AES-256-GCM
4. Returns your original data, fresh and untouched

### `validate_key(key: &[u8]) -> bool`
A humble helper that just checks if your key is 32 bytes. That's it. That's the function.

## Running Tests 🧪

Want to see the magic happen? Just run:

```bash
cargo test
```

You'll see:
- ✅ Key validation (yes, we check if you're doing it right)
- ✅ Encrypt/Decrypt round-trip (data in = data out)
- ✅ Invalid key panic (we throw a fit if you give us bad keys)

All tests are chilling in the `tests/` folder, organized and happy.

## The Not-So-Serious FAQ 🤷

**Q: What if my key isn't 32 bytes?**  
A: We panic. Loudly. With a message saying exactly why.

**Q: Can I reuse the same nonce?**  
A: No. Don't. We generate a random one every time, so you don't have to think about it.

**Q: Is this production-ready?**  
A: Define "production." For your side project? Absolutely. For protecting nuclear codes? Maybe get a security expert's blessing first.

**Q: Can I use a smaller key?**  
A: You could, but we won't let you. AES-256 means 256 bits = 32 bytes. This is the way.

## Project Structure 📁

```
rust_cripto/
├── src/
│   ├── lib.rs                 # Entry point
│   └── crypto/
│       ├── mod.rs             # Module declarations
│       ├── encrypt.rs         # The encryption logic
│       ├── decrypt.rs         # The decryption logic
│       └── utils/
│           ├── mod.rs
│           └── utils.rs       # validate_key lives here
├── tests/
│   └── encrypt_tests.rs       # All the tests (organized and chill)
├── Cargo.toml                 # Dependencies and config
└── README.md                  # You are here 👈
```

## Dependencies 📦

We keep it minimal:
- **aes-gcm** (0.10): The real MVP of encryption
- **aead** (0.4): Authenticated encryption interface
- **rand_core** (0.6.4): Random number generation (for those nonces)

## A Little Philosophy 🧠

Cryptography doesn't need to be scary. We've wrapped the complexity in a nice, simple API that just does what you ask. Want to encrypt something? Hand it over. Want it back? We'll give it back. That's the whole story.

No tricks. No footguns. Just smooth, reliable encryption.

## License & Vibes 🎉

This project is licensed under the MIT License.

Feel free to use this however you like. We're just here to make cryptography a little more chill for everyone.

---

**Now go forth and encrypt with confidence!** 🚀🔐

*P.S. If something breaks, blame Rust. It's definitely Rust's fault. (It's not.)*

