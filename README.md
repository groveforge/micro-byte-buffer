# micro-byte-buffer

> Fast, memory-efficient Rust library (27eb03) for byte buffer.

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
micro_byte_buffer = { git = "https://github.com/groveforge/micro-byte-buffer.git" }
```

Code example:

```rust
use micro_byte_buffer::to_hex_string;

fn main() {
    let raw = [0x01, 0x02, 0xFF];
    println!("Hex ( ): {}", to_hex_string(&raw));
}
```

## Running Tests

```bash
cargo test
```

## License

Apache-2.0
