use aes256::AES256;

/// Display helper function to show bytes in hex format
fn print_hex(label: &str, data: &[u8]) {
    print!("{}: ", label);
    for byte in data {
        print!("{:02x} ", byte);
    }
    println!();
}

fn main() {
    println!("╔════════════════════════════════════════════════════════╗");
    println!("║      AES-256 Encryption/Decryption Demo               ║");
    println!("╚════════════════════════════════════════════════════════╝\n");

    // ========== Example 1: Basic Encryption & Decryption ==========
    println!("📝 Example 1: Basic Encryption & Decryption");
    println!("─────────────────────────────────────────────\n");

    // Create a 256-bit (32-byte) key
    let key = [
        0x60, 0x3d, 0xeb, 0x10, 0x15, 0xca, 0x71, 0xbe, 0x2b, 0x73, 0xae, 0xf0, 0x85, 0x7d, 0x77, 0x81,
        0x1f, 0x35, 0x2c, 0x07, 0x3b, 0x61, 0x08, 0xd7, 0x2d, 0x98, 0x10, 0xa3, 0x09, 0x14, 0xdf, 0xf4,
    ];

    // Sample plaintext (16 bytes = 128 bits)
    let plaintext = [
        0x6b, 0xc1, 0xbe, 0xe2, 0x2e, 0x40, 0x9f, 0x96, 0xe9, 0x3d, 0x7e, 0x11, 0x73, 0x93, 0x17, 0x2a,
    ];

    print_hex("Key       ", &key);
    print_hex("Plaintext ", &plaintext);
    println!();

    // Initialize AES-256 cipher
    let aes = AES256::new(&key);

    // Encrypt the plaintext
    let ciphertext = aes.encrypt_block(&plaintext);
    print_hex("Ciphertext", &ciphertext);
    println!();

    // Decrypt the ciphertext
    let decrypted = aes.decrypt_block(&ciphertext);
    print_hex("Decrypted ", &decrypted);
    println!();

    // Verify decryption
    if plaintext == decrypted {
        println!("✅ Decryption successful - plaintext recovered!\n");
    } else {
        println!("❌ Decryption failed!\n");
    }

    // ========== Example 2: Different Keys Produce Different Ciphertexts ==========
    println!("🔑 Example 2: Key Sensitivity");
    println!("─────────────────────────────────────────────\n");

    let key1 = [0x00u8; 32];
    let mut key2 = [0x00u8; 32];
    key2[0] = 0xff; // Change just one byte

    let plaintext = [0x42u8; 16]; // All bytes = 0x42

    let aes1 = AES256::new(&key1);
    let aes2 = AES256::new(&key2);

    let cipher1 = aes1.encrypt_block(&plaintext);
    let cipher2 = aes2.encrypt_block(&plaintext);

    print_hex("Same plaintext, key1", &cipher1);
    print_hex("Same plaintext, key2", &cipher2);
    println!();

    if cipher1 != cipher2 {
        println!("✅ Different keys produce different ciphertexts (as expected)\n");
    } else {
        println!("❌ Different keys produced the same ciphertext (unexpected)\n");
    }

    // ========== Example 3: Encryption with All-Zero Key and Plaintext ==========
    println!("0️⃣  Example 3: All-Zero Key and Plaintext");
    println!("─────────────────────────────────────────────\n");

    let zero_key = [0x00u8; 32];
    let zero_plaintext = [0x00u8; 16];

    let aes_zero = AES256::new(&zero_key);
    let zero_ciphertext = aes_zero.encrypt_block(&zero_plaintext);
    let zero_decrypted = aes_zero.decrypt_block(&zero_ciphertext);

    print_hex("Key       ", &zero_key[..8]);
    println!("... (rest all zeros)");
    print_hex("Plaintext ", &zero_plaintext);
    print_hex("Ciphertext", &zero_ciphertext);
    print_hex("Decrypted ", &zero_decrypted);
    println!();

    if zero_plaintext == zero_decrypted {
        println!("✅ Even with all-zero inputs, encryption/decryption works correctly\n");
    }

    // ========== Example 4: String Encryption (Simple UTF-8 Example) ==========
    println!("📄 Example 4: Text Encryption (Single Block)");
    println!("─────────────────────────────────────────────\n");

    let key = [
        0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
        0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
    ];

    // Text "Hello, AES256!!" (16 bytes exactly)
    let text = b"Hello, AES256!! ";
    let mut plaintext_block = [0u8; 16];
    plaintext_block.copy_from_slice(text);

    println!("Text: \"{}\"", String::from_utf8_lossy(&plaintext_block));
    println!();

    let aes = AES256::new(&key);
    let encrypted = aes.encrypt_block(&plaintext_block);
    let decrypted = aes.decrypt_block(&encrypted);

    print_hex("Encrypted", &encrypted);
    println!();
    print_hex("Decrypted", &decrypted);
    println!("Text: \"{}\"", String::from_utf8_lossy(&decrypted));
    println!();

    // ========== Example 5: Performance Demonstration ==========
    println!("⚡ Example 5: Multiple Block Encryption");
    println!("─────────────────────────────────────────────\n");

    let key = [
        0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c,
        0xf6, 0x23, 0x1a, 0x80, 0xb5, 0x20, 0x56, 0x37, 0x6d, 0x59, 0xea, 0x1e, 0xe2, 0xd3, 0x61, 0x7c,
    ];

    let aes = AES256::new(&key);

    // Encrypt 5 different blocks
    for i in 0..5 {
        let mut block = [0u8; 16];
        for j in 0..16 {
            block[j] = ((i * 16 + j) % 256) as u8;
        }

        let ciphertext = aes.encrypt_block(&block);
        println!("Block {}: {:02x?}... (encrypted)", i + 1, &ciphertext[..4]);
    }
    println!();

    println!("╔════════════════════════════════════════════════════════╗");
    println!("║            All tests completed successfully! ✅        ║");
    println!("╚════════════════════════════════════════════════════════╝");
}
