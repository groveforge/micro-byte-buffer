use micro_byte_buffer::{is_printable_ascii, to_hex_string};

fn main() {
    let sample = b"groveforge-27eb03";
    println!("Hex: {}", to_hex_string(sample));
    println!("Printable: {}", is_printable_ascii(sample));
}
