# AES-256 Encryption Implementation in Rust

A **comprehensive, well-documented** implementation of the Advanced Encryption Standard (AES) with 256-bit keys, written in pure Rust. This project is designed for **educational purposes** — helping developers understand how AES-256 encryption works at the algorithmic level, similar to a C implementation.

> **⚠️ Educational Purpose**: This implementation is designed to be easily understood and educational. For production use, consider using vetted cryptographic libraries like `aes` or `ring`.

## Table of Contents

- [Features](#features)
- [How AES-256 Works](#how-aes-256-works)
  - [Overview](#overview)
  - [Key Concepts](#key-concepts)
  - [The Encryption Process](#the-encryption-process)
  - [The Decryption Process](#the-decryption-process)
- [Implementation Details](#implementation-details)
  - [Key Expansion](#key-expansion)
  - [SubBytes Transformation](#subbytes-transformation)
  - [ShiftRows Transformation](#shiftrows-transformation)
  - [MixColumns Transformation](#mixcolumns-transformation)
  - [AddRoundKey Transformation](#addroundkey-transformation)
- [Installation](#installation)
- [Usage](#usage)
  - [Basic Encryption](#basic-encryption)
  - [Decryption](#decryption)
  - [Full Example](#full-example)
- [API Reference](#api-reference)
- [Testing](#testing)
- [Building from Source](#building-from-source)
- [File Structure](#file-structure)
- [Contributing](#contributing)
- [License](#license)
- [References](#references)

---

## Features

✅ **Pure Rust Implementation** - No external cryptographic dependencies  
✅ **Educational Code** - Clear, well-commented code explaining each step  
✅ **AES-256 Support** - Full 256-bit key support with 14 rounds  
✅ **ECB Mode** - Electronic Codebook mode for single block encryption/decryption  
✅ **Comprehensive Documentation** - Extensive README and inline comments  
✅ **Well-Tested** - Unit tests included for verification  
✅ **Zero Dependencies** - Core library uses only Rust standard library  

---

## How AES-256 Works

### Overview

**AES (Advanced Encryption Standard)** is a symmetric-key block cipher adopted by the U.S. government as a federal standard. It operates on 128-bit blocks of data and supports three key sizes:

- **AES-128**: 128-bit key (10 rounds)
- **AES-192**: 192-bit key (12 rounds)
- **AES-256**: 256-bit key (14 rounds) ← **This implementation**

### Key Concepts

#### 1. **Symmetric Encryption**
Both encryption and decryption use the same key. If you encrypt plaintext with key K to get ciphertext C, you decrypt C with key K to recover the plaintext.

```
Plaintext + Key → [AES Encryption] → Ciphertext
Ciphertext + Key → [AES Decryption] → Plaintext
```

#### 2. **Block Size**
AES always operates on 128-bit (16-byte) blocks, regardless of key size. If your data is larger, you need to use a mode of operation (like CBC, CTR, etc.).

#### 3. **Key Schedule (Key Expansion)**
Before encryption, the 256-bit key is expanded into 60 round key words (15 round keys for 14 main rounds + 1 initial round). This is done once during cipher initialization.

#### 4. **Rounds**
AES-256 performs **14 full rounds** of transformations, each consisting of:
1. **SubBytes** - Non-linear byte substitution
2. **ShiftRows** - Byte permutation
3. **MixColumns** - Linear mixing of columns (except in the final round)
4. **AddRoundKey** - XOR with round key

### The Encryption Process

Here's the high-level flow:

```
Input: 128-bit plaintext block, 256-bit key

1. Initialize: Expand key into 60 words (15 round keys)
2. Initial AddRoundKey: XOR plaintext with round key 0
3. For rounds 1 to 13:
   - SubBytes: Apply S-box to every byte
   - ShiftRows: Shift bytes within rows
   - MixColumns: Mix columns in Galois Field
   - AddRoundKey: XOR with round key
4. Final Round (round 14, no MixColumns):
   - SubBytes
   - ShiftRows
   - AddRoundKey

Output: 128-bit ciphertext block
```

### The Decryption Process

Decryption reverses the encryption process using inverse transformations:

```
Input: 128-bit ciphertext block, 256-bit key

1. Initialize: Expand key into 60 words (same as encryption)
2. Initial AddRoundKey: XOR ciphertext with round key 14
3. For rounds 13 down to 1:
   - InvShiftRows: Inverse shift rows
   - InvSubBytes: Apply inverse S-box
   - AddRoundKey: XOR with round key
   - InvMixColumns: Inverse mix columns
4. Final Round (round 0, no InvMixColumns):
   - InvShiftRows
   - InvSubBytes
   - AddRoundKey

Output: 128-bit plaintext block
```

---

## Implementation Details

This section explains the mathematical and algorithmic foundation of each transformation.

### Key Expansion

**Purpose**: Generate all round keys from the master key.

**For AES-256**:
- Input: 32-byte (256-bit) key
- Output: 60 words (240 bytes) representing 15 round keys
- Pattern: Every 8 words represent one round

**Algorithm**:
1. Load the first 8 words from the key
2. For word i from 8 to 59:
   - If i % 8 == 0: Apply RotWord, SubWord, XOR with Rcon
   - Else if i % 8 == 4: Apply SubWord
   - XOR with word (i - 8)

**RotWord**: Rotate bytes left: `[a0, a1, a2, a3] → [a1, a2, a3, a0]`  
**SubWord**: Apply S-box to all 4 bytes  
**Rcon**: Round constant, predefined values for each round

```rust
// Example from our implementation:
for i in 8..60 {
    let mut temp = round_keys[i - 1];
    if i % 8 == 0 {
        temp = SubWord(RotWord(temp)) ^ (RCON[(i/8)-1] << 24);
    } else if i % 8 == 4 {
        temp = SubWord(temp);
    }
    round_keys[i] = round_keys[i - 8] ^ temp;
}
```

### SubBytes Transformation

**Purpose**: Introduce non-linearity through byte substitution.

**Method**: Replace each byte with a value from the S-box (Substitution box).

**The S-box**:
- Pre-computed lookup table of 256 values
- Each byte (0-255) maps to a unique output byte
- Based on modular inverse in Galois Field GF(2^8) followed by affine transformation
- Same S-box used in all rounds

**Example**:
```
Input byte:  0x19
S-box lookup: SBOX[0x19] = 0xd4
Output: 0xd4
```

**State Layout** (16 bytes in 4×4 matrix):
```
[0]  [4]  [8]  [12]
[1]  [5]  [9]  [13]
[2]  [6]  [10] [14]
[3]  [7]  [11] [15]
```

**Rust Implementation**:
```rust
fn sub_bytes(&self, state: &mut [u8; 16]) {
    for byte in state.iter_mut() {
        *byte = SBOX[*byte as usize];
    }
}
```

### ShiftRows Transformation

**Purpose**: Provide diffusion (spread plaintext bits across ciphertext).

**Method**: Cyclically shift bytes in each row.

```
Input State:          Output State:
[0]  [4]  [8]  [12]   [0]  [4]  [8]  [12]
[1]  [5]  [9]  [13] → [5]  [9]  [13] [1]
[2]  [6]  [10] [14]   [10] [14] [2]  [6]
[3]  [7]  [11] [15]   [15] [3]  [7]  [11]

Shift amounts:
- Row 0: No shift
- Row 1: Shift left by 1 byte
- Row 2: Shift left by 2 bytes
- Row 3: Shift left by 3 bytes
```

**Why?**: Without ShiftRows, changes in one column wouldn't affect other columns in the next round. ShiftRows ensures that bytes mix across different columns.

### MixColumns Transformation

**Purpose**: Maximize diffusion within columns (bit spreading).

**Method**: Treat each column as a polynomial and multiply it by a fixed polynomial modulo $(x^4 + 1)$ in Galois Field GF(2^8).

**Matrix Multiplication in GF(2^8)**:
```
[2 3 1 1]   [b0]
[1 2 3 1] × [b1]
[1 1 2 3]   [b2]
[3 1 1 2]   [b3]
```

Where multiplication is Galois Field multiplication (not ordinary arithmetic).

**Galois Field Multiplication**:
- Multiplication by 2: Shift left; if overflow, XOR with 0x1B
- Multiplication by 3: Multiply by 2, then XOR with original
- Multiplication by other constants: Pre-computed lookup tables

**Example**:
```
2 × 0x57 = 0xAE (if MSB clear, shift left)
3 × 0x57 = 2 × 0x57 ⊕ 0x57 = 0xAE ⊕ 0x57 = 0xF5
```

**Rust with Lookup Tables**:
```rust
fn mix_columns(&self, state: &mut [u8; 16]) {
    for col in 0..4 {
        let b0 = state[col];
        let b1 = state[col + 4];
        let b2 = state[col + 8];
        let b3 = state[col + 12];
        
        state[col] = GMUL2[b0] ^ GMUL3[b1] ^ b2 ^ b3;
        state[col + 4] = b0 ^ GMUL2[b1] ^ GMUL3[b2] ^ b3;
        state[col + 8] = b0 ^ b1 ^ GMUL2[b2] ^ GMUL3[b3];
        state[col + 12] = GMUL3[b0] ^ b1 ^ b2 ^ GMUL2[b3];
    }
}
```

### AddRoundKey Transformation

**Purpose**: Combine the current state with the round key.

**Method**: XOR each 4-byte word of the state with a round key word.

```
Input State:  [s0] [s4] [s8]  [s12]
              [s1] [s5] [s9]  [s13]
              [s2] [s6] [s10] [s14]
              [s3] [s7] [s11] [s15]

Round Key:    [k0] [k1] [k2]  [k3]
              [k4] [k5] [k6]  [k7]
              ...

Output:       [s0^k0] [s4^k1] [s8^k2]   [s12^k3]
              [s1^k4] [s5^k5] [s9^k6]   [s13^k7]
              ...
```

**Rust Implementation**:
```rust
fn add_round_key(&self, state: &mut [u8; 16], round: usize) {
    for i in 0..4 {
        let round_key = self.round_keys[round * 4 + i];
        let round_key_bytes = round_key.to_be_bytes();
        
        for j in 0..4 {
            state[i * 4 + j] ^= round_key_bytes[j];
        }
    }
}
```

---

## Installation

### As a Library

Add to your `Cargo.toml`:

```toml
[dependencies]
aes256 = { path = "../AES-256" }
```

Or clone from GitHub:

```toml
[dependencies]
aes256 = { git = "https://github.com/yourusername/aes256.git" }
```

### Local Development

Clone the repository:

```bash
git clone https://github.com/yourusername/aes256.git
cd aes256
```

---

## Usage

### Basic Encryption

```rust
use aes256::AES256;

fn main() {
    // Create a 256-bit (32-byte) key
    let key = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
        0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
    ];
    
    // Plaintext: 128 bits (16 bytes)
    let plaintext = [
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
        0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
    ];
    
    // Initialize AES with the key
    let aes = AES256::new(&key);
    
    // Encrypt the block
    let ciphertext = aes.encrypt_block(&plaintext);
    
    println!("Plaintext:  {:02x?}", plaintext);
    println!("Ciphertext: {:02x?}", ciphertext);
}
```

### Decryption

```rust
use aes256::AES256;

fn main() {
    let key = [0u8; 32]; // 32-byte key
    let ciphertext = [0u8; 16]; // 16-byte ciphertext
    
    let aes = AES256::new(&key);
    let plaintext = aes.decrypt_block(&ciphertext);
    
    println!("Decrypted: {:02x?}", plaintext);
}
```

### Full Example

```rust
use aes256::AES256;

fn main() {
    // Key: 32 bytes (256 bits)
    let key = [
        0x60, 0x3d, 0xeb, 0x10, 0x15, 0xca, 0x71, 0xbe,
        0x2b, 0x73, 0xae, 0xf0, 0x85, 0x7d, 0x77, 0x81,
        0x1f, 0x35, 0x2c, 0x07, 0x3b, 0x61, 0x08, 0xd7,
        0x2d, 0x98, 0x10, 0xa3, 0x09, 0x14, 0xdf, 0xf4,
    ];
    
    // Plaintext: 16 bytes (128 bits)
    let plaintext = [
        0x6b, 0xc1, 0xbe, 0xe2, 0x2e, 0x40, 0x9f, 0x96,
        0xe9, 0x3d, 0x7e, 0x11, 0x73, 0x93, 0x17, 0x2a,
    ];
    
    // Create AES cipher
    let aes = AES256::new(&key);
    
    // Encrypt
    let ciphertext = aes.encrypt_block(&plaintext);
    println!("Ciphertext: {:02x?}", ciphertext);
    
    // Decrypt
    let decrypted = aes.decrypt_block(&ciphertext);
    println!("Decrypted:  {:02x?}", decrypted);
    
    // Verify
    assert_eq!(plaintext, decrypted);
    println!("✓ Encryption/Decryption verified!");
}
```

---

## API Reference

### `AES256::new(key: &[u8; 32]) -> AES256`

Creates a new AES-256 cipher with the given 256-bit key.

**Parameters**:
- `key`: A 32-byte array representing the 256-bit encryption key

**Returns**: An `AES256` struct ready for encryption/decryption

**Example**:
```rust
let key = [0u8; 32];
let aes = AES256::new(&key);
```

---

### `aes.encrypt_block(plaintext: &[u8; 16]) -> [u8; 16]`

Encrypts a single 128-bit block of plaintext.

**Parameters**:
- `plaintext`: A 16-byte array containing the plaintext block

**Returns**: A 16-byte array containing the encrypted ciphertext

**Example**:
```rust
let plaintext = [0u8; 16];
let ciphertext = aes.encrypt_block(&plaintext);
```

---

### `aes.decrypt_block(ciphertext: &[u8; 16]) -> [u8; 16]`

Decrypts a single 128-bit block of ciphertext.

**Parameters**:
- `ciphertext`: A 16-byte array containing the encrypted ciphertext

**Returns**: A 16-byte array containing the decrypted plaintext

**Example**:
```rust
let ciphertext = [0u8; 16];
let plaintext = aes.decrypt_block(&ciphertext);
```

---

## Testing

Run all tests:

```bash
cargo test
```

Run tests with output:

```bash
cargo test -- --nocapture
```

### Included Tests

1. **`test_encrypt_decrypt`** - Verify that decryption recovers original plaintext
2. **`test_zero_key_and_plaintext`** - Test with all-zero key and plaintext
3. **`test_different_keys_produce_different_ciphertexts`** - Verify key sensitivity

---

## Building from Source

### Prerequisites

- Rust 1.56 or newer
- Cargo

### Build

```bash
cargo build --release
```

### Run Examples

```bash
cargo run --example basic
```

### Generate Documentation

```bash
cargo doc --open
```

---

## File Structure

```
aes256/
├── Cargo.toml              # Project manifest
├── README.md               # This file
├── src/
│   ├── lib.rs              # Main AES-256 implementation
│   └── main.rs             # Example usage
├── examples/
│   └── basic.rs            # Basic usage example
└── tests/
    └── integration_tests.rs # Integration tests
```

---

## Key Concepts Recap

| Concept | Purpose | Method |
|---------|---------|--------|
| **Key Expansion** | Generate round keys | RotWord, SubWord, Rcon XOR |
| **SubBytes** | Non-linear substitution | S-box lookup table |
| **ShiftRows** | Byte permutation | Cyclic shift rows |
| **MixColumns** | Column mixing | Galois Field multiplication |
| **AddRoundKey** | Key incorporation | XOR with round key |

---

## Security Considerations

⚠️ **Important**: This implementation is **not suitable for production use** without additional review. For production, use a vetted library like:

- [`aes`](https://crates.io/crates/aes) - Pure Rust AES implementation
- [`ring`](https://crates.io/crates/ring) - Cryptographic operations
- [`openssl`](https://crates.io/crates/openssl) - OpenSSL bindings

**Why this is educational-only**:
1. No protection against timing attacks
2. No constant-time operations for sensitive values
3. Single-block ECB mode only (not secure for messages > 16 bytes)
4. No authentication (MAC/AEAD)

**For real usage**:
- Use authenticated encryption (AES-GCM)
- Use a proper mode of operation (CBC, CTR, etc.)
- Use a cryptographically-secure random number generator for IVs
- Never reuse keys with the same IV

---

## Contributing

Contributions are welcome! Areas for improvement:

1. Additional modes of operation (CBC, CTR, GCM)
2. Performance optimizations
3. More comprehensive tests
4. Support for AES-128 and AES-192
5. Better error handling

Please feel free to fork and submit pull requests!

---

## License

This project is licensed under the **MIT License** - see the [LICENSE](LICENSE) file for details.

### FIPS 197 Compliance

This implementation follows the **Federal Information Processing Standard (FIPS) 197** specification for the Advanced Encryption Standard.

---

## References

1. **FIPS 197** - Federal Information Processing Standards Publication 197: Advanced Encryption Standard  
   https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.197.pdf

2. **The Design of Rijndael** by Joan Daemen and Vincent Rijmen  
   https://link.springer.com/book/10.1007/978-3-662-04326-6

3. **Understanding AES** - Comprehensive AES Tutorial  
   http://www.moserware.com/2009/09/stick-figure-guide-to-aes.html

4. **Galois Field Arithmetic** - Mathematical foundations  
   https://en.wikipedia.org/wiki/Galois/Counter_Mode

5. **Rust Documentation** - https://doc.rust-lang.org/

---

## Questions & Support

For questions or issues:

1. Check the inline code documentation
2. Review the test cases in `src/lib.rs`
3. See the examples in `examples/` and `src/main.rs`
4. Refer to FIPS 197 specification for algorithm details

---

## Changelog

### v1.0.0
- Initial release
- Full AES-256 implementation
- Encryption and decryption support
- Comprehensive documentation
- Unit tests

---

**Happy encrypting! 🔐**
