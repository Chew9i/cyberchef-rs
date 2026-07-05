# CyberChef-RS

A CyberChef-inspired command-line utility written in Rust.

CyberChef-RS is a lightweight command-line application that provides common data transformation, encoding, decoding, hashing, extraction, and analysis operations. It is designed as a simplified version of CyberChef for terminal users while demonstrating clean Rust architecture, modular design, error handling, and automated testing.

---

## Features

The application implements the following **15 operations**:

| Category | Operation |
|----------|-----------|
| Encoding | Base64 Encode |
| Decoding | Base64 Decode |
| Encoding | Hex Encode |
| Decoding | Hex Decode |
| Encoding | URL Encode |
| Decoding | URL Decode |
| Hashing | SHA-256 |
| Hashing | MD5 |
| Transformation | ROT13 |
| Transformation | XOR Encryption |
| Extraction | Extract IPv4 Addresses |
| Extraction | Extract URLs |
| Extraction | Extract Email Addresses |
| Analysis | Text Statistics |
| Analysis | Shannon Entropy |

---

## Project Structure

```
cyberchef-rs/
│
├── Cargo.toml
├── Cargo.lock
├── Dockerfile
├── README.md
│
├── examples/
│   └── sample.txt
│
├── tests/
│
└── src/
    ├── main.rs
    ├── cli.rs
    ├── errors.rs
    │
    └── operations/
        ├── mod.rs
        ├── base64.rs
        ├── hex.rs
        ├── url.rs
        ├── hash.rs
        ├── rot13.rs
        ├── xor.rs
        ├── extract.rs
        ├── stats.rs
        └── entropy.rs
```

---

# Requirements

- Rust 1.94 or newer
- Cargo
- Docker (optional)

---

# Installation

Clone the repository

```bash
git clone <repository-url>
cd cyberchef-rs
```

Build the project

```bash
cargo build --release
```

Run the application

```bash
cargo run -- --help
```

---

# Usage

General syntax

```bash
cargo run -- <command> [arguments]
```

---

## Available Commands

### Base64 Encode

```bash
cargo run -- base64-encode hello
```

Output

```
aGVsbG8=
```

---

### Base64 Decode

```bash
cargo run -- base64-decode aGVsbG8=
```

Output

```
hello
```

---

### Hex Encode

```bash
cargo run -- hex-encode hello
```

Output

```
68656c6c6f
```

---

### Hex Decode

```bash
cargo run -- hex-decode 68656c6c6f
```

Output

```
hello
```

---

### URL Encode

```bash
cargo run -- url-encode "Hello World!"
```

Output

```
Hello%20World%21
```

---

### URL Decode

```bash
cargo run -- url-decode Hello%20World%21
```

Output

```
Hello World!
```

---

### SHA-256

```bash
cargo run -- sha256 hello
```

Output

```
2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824
```

---

### MD5

```bash
cargo run -- md5 hello
```

Output

```
5d41402abc4b2a76b9719d911017c592
```

---

### ROT13

```bash
cargo run -- rot13 hello
```

Output

```
uryyb
```

---

### XOR

```bash
cargo run -- xor hello --key key
```

Output

```
030015070a
```

---

### Extract IP Addresses

```bash
cargo run -- extract-ip examples/sample.txt
```

---

### Extract URLs

```bash
cargo run -- extract-url examples/sample.txt
```

---

### Extract Email Addresses

```bash
cargo run -- extract-email examples/sample.txt
```

---

### Text Statistics

```bash
cargo run -- stats examples/sample.txt
```

Example output

```
Characters : 277
Words      : 21
Lines      : 12
```

---

### Shannon Entropy

```bash
cargo run -- entropy examples/sample.txt
```

Example output

```
Entropy: 4.9860 bits/byte
```

---

# Running Tests

Run all unit tests

```bash
cargo test
```

Current result

```
running 15 tests

15 passed
0 failed
```

---

# Code Quality

Format the project

```bash
cargo fmt
```

Verify formatting

```bash
cargo fmt --check
```

Static analysis

```bash
cargo clippy -- -D warnings
```

The project builds without warnings.

---

# Docker

Build the Docker image

```bash
docker build -t cyberchef-rs .
```

Run SHA-256

```bash
docker run --rm cyberchef-rs sha256 hello
```

Run Base64

```bash
docker run --rm cyberchef-rs base64-encode hello
```

Run ROT13

```bash
docker run --rm cyberchef-rs rot13 hello
```

Extract IP addresses

```bash
docker run --rm cyberchef-rs extract-ip examples/sample.txt
```

---

# Dependencies

The project uses the following Rust crates:

- clap
- base64
- hex
- urlencoding
- sha2
- md5
- regex
- thiserror

---

# Error Handling

The application provides meaningful error messages for invalid inputs such as:

- Invalid Base64 strings
- Invalid hexadecimal strings
- Missing files
- Invalid command arguments

Errors are handled using Rust's `Result` type.

---

# Testing Strategy

Each module includes unit tests covering its core functionality.

The project currently contains **15 passing unit tests** validating:

- Encoding
- Decoding
- Hashing
- ROT13
- XOR
- Extraction
- Statistics
- Entropy

---

# Limitations

Current limitations include:

- IPv4 extraction uses regular expressions without validating octet ranges.
- XOR operation outputs hexadecimal only.
- Only UTF-8 text input is supported.
- No graphical interface is provided.

---

# Future Improvements

Possible future enhancements include:

- Base32 support
- Binary encoding/decoding
- AES encryption/decryption
- File hashing
- JSON and XML formatting
- Compression utilities
- Interactive mode
- Plugin system

---

# Author
Zeinebou Elhachmi

**Master 1 Cybersecurity**

Programming with Rust Project

CyberChef-RS

2026