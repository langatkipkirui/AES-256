# AES-256 Rust Implementation - Quick Start Guide

## 🚀 Quick Start

### Build the Project
```bash
cargo build --release
```

### Run the Examples
```bash
cargo run --release
```

### Run Tests
```bash
cargo test --lib
```

### Generate Documentation
```bash
cargo doc --open
```

---

## 📁 Project Structure

```
aes256/
├── Cargo.toml              # Project manifest & dependencies
├── Cargo.lock              # Locked dependency versions
├── LICENSE                 # MIT License
├── README.md               # Comprehensive documentation (READ THIS FIRST!)
├── QUICKSTART.md           # This file
├── src/
│   ├── lib.rs              # Core AES-256 implementation (400+ lines of documented code)
│   └── main.rs             # 5 working examples demonstrating the library
└── target/                 # Build output (ignored by git)
```

---

## 💡 Key Features

✅ **Pure Rust** - No external cryptographic dependencies  
✅ **Educational** - Clear, well-documented code for learning  
✅ **Complete** - Full AES-256 implementation with 14 rounds  
✅ **Tested** - Includes unit tests for correctness  
✅ **Documented** - 200+ line comprehensive README with algorithm explanations  
✅ **Practical Examples** - 5 different usage examples in main.rs  

---

## 📚 Learning Resources

### In the Code:
1. **lib.rs** - Start here to understand the algorithm
   - S-box and lookup tables
   - Key expansion
   - SubBytes, ShiftRows, MixColumns, AddRoundKey transformations
   - Encryption and decryption functions

2. **main.rs** - Run these examples to see it in action
   - Example 1: Basic encryption/decryption
   - Example 2: Key sensitivity
   - Example 3: All-zero inputs
   - Example 4: Text encryption
   - Example 5: Multiple blocks

### In the README:
- How AES-256 works conceptually
- Step-by-step algorithm explanation
- Mathematical foundations (Galois Field arithmetic)
- Complete API reference
- Security considerations

---

## 🔧 Usage Example

```rust
use aes256::AES256;

fn main() {
    // Create a 256-bit key
    let key = [0u8; 32];
    
    // Create plaintext (16 bytes = 128 bits)
    let plaintext = [
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
    ];
    
    // Initialize cipher
    let aes = AES256::new(&key);
    
    // Encrypt
    let ciphertext = aes.encrypt_block(&plaintext);
    
    // Decrypt
    let decrypted = aes.decrypt_block(&ciphertext);
    
    assert_eq!(plaintext, decrypted);
}
```

---

## 🎯 Next Steps

### To Learn:
1. Read **README.md** for algorithm details
2. Study **src/lib.rs** - start with `new()` function
3. Run **main.rs** examples to see it work
4. Read inline comments explaining each transformation

### To Extend:
1. Implement CBC mode (requires IV handling)
2. Implement CTR mode (counter mode)
3. Implement GCM (Galois/Counter Mode) for authenticated encryption
4. Add support for AES-128 and AES-192

### For Production:
⚠️ **Do NOT use for production!**  
Use vetted libraries instead:
- `aes` crate - Pure Rust AES
- `ring` crate - High-security cryptography
- `openssl` crate - OpenSSL bindings

---

## 📖 Algorithm Overview

### Encryption (14 rounds):
1. **Initial Round**: AddRoundKey with round key 0
2. **Main Rounds 1-13**:
   - SubBytes: S-box substitution
   - ShiftRows: Byte permutation
   - MixColumns: Column mixing in Galois Field
   - AddRoundKey: XOR with round key
3. **Final Round 14** (no MixColumns):
   - SubBytes
   - ShiftRows
   - AddRoundKey

### Decryption:
Reverse process using inverse transformations (InvSubBytes, InvShiftRows, InvMixColumns).

---

## 🔐 Security Notes

This implementation is **for educational purposes only**. For production use:

1. **Use authenticated encryption** (AES-GCM) instead of ECB
2. **Never reuse key+IV combinations** with the same mode
3. **Use cryptographically-secure random** for key generation
4. **Protect keys in memory** (this implementation doesn't)
5. **Defend against timing attacks** (not implemented here)
6. **Use PBKDF2 or Argon2** for key derivation from passwords

---

## 📞 Getting Help

1. **Read the README.md** - Has extensive documentation
2. **Check examples in main.rs** - 5 complete working examples
3. **Review FIPS 197** - The official AES specification
4. **Run tests** - `cargo test --lib` shows what works

---

## 📄 References

- [FIPS 197 - AES Specification](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.197.pdf)
- [The Design of Rijndael](https://link.springer.com/book/10.1007/978-3-662-04326-6)
- [Rust Documentation](https://doc.rust-lang.org/)
- [Galois Field Arithmetic](https://en.wikipedia.org/wiki/Galois/Counter_Mode)

---

## 🤝 Contributing

Contributions welcome! Areas for improvement:
- Additional encryption modes (CBC, CTR, GCM)
- Performance optimization
- Support for AES-128 and AES-192
- Constant-time implementations
- Timing attack resistance

---

**Happy encrypting! 🔐**
