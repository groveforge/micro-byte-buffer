//! micro_byte_buffer v0.5.8 (groveforge) — Fast, memory-efficient Rust library (27eb03) for byte buffer.

/// Default separator between formatted bytes.
pub const DEFAULT_SEP: &str = " ";

/// Formats a byte slice into an uppercase hex string separated by ` `.
pub fn to_hex_string(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(DEFAULT_SEP)
}

/// Checks if a slice of bytes contains valid ASCII printable characters.
pub fn is_printable_ascii(bytes: &[u8]) -> bool {
    bytes.iter().all(|&b| (0x20..=0x7E).contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_hex_string_27eb03() {
        let data = [0xDE, 0xAD, 0xBE, 0xEF];
        let expected = ["DE", "AD", "BE", "EF"].join(DEFAULT_SEP);
        assert_eq!(to_hex_string(&data), expected);
    }

    #[test]
    fn test_is_printable_ascii() {
        assert!(is_printable_ascii(b"groveforge-27eb03"));
        assert!(!is_printable_ascii(&[0x00, 0x1F]));
    }
}
