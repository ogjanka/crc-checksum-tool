//! CRC-32 (IEEE 802.3) and Adler-32 implementations built on `std` only.

const CRC32_POLYNOMIAL: u32 = 0xEDB8_8320;
const ADLER_MODULUS: u32 = 65521;

/// Build the 256 entry lookup table for the reflected polynomial.
fn crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 {
                (value >> 1) ^ CRC32_POLYNOMIAL
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

/// Streaming CRC-32 state.
pub struct Crc32 {
    table: [u32; 256],
    state: u32,
}

impl Crc32 {
    /// Start a digest with the standard all-ones initial value.
    pub fn new() -> Crc32 {
        Crc32 {
            table: crc32_table(),
            state: 0xFFFF_FFFF,
        }
    }

    /// Fold another chunk into the running digest.
    pub fn update(&mut self, data: &[u8]) {
        for &byte in data {
            let slot = ((self.state ^ u32::from(byte)) & 0xFF) as usize;
            self.state = (self.state >> 8) ^ self.table[slot];
        }
    }

    /// Return the finalised checksum, undoing the initial inversion.
    pub fn finish(&self) -> u32 {
        self.state ^ 0xFFFF_FFFF
    }
}

impl Default for Crc32 {
    fn default() -> Crc32 {
        Crc32::new()
    }
}

/// Streaming Adler-32 state.
pub struct Adler32 {
    a: u32,
    b: u32,
}

impl Adler32 {
    /// Start a digest with the standard seed values.
    pub fn new() -> Adler32 {
        Adler32 { a: 1, b: 0 }
    }

    /// Fold another chunk into the running digest.
    pub fn update(&mut self, data: &[u8]) {
        for &byte in data {
            self.a = (self.a + u32::from(byte)) % ADLER_MODULUS;
            self.b = (self.b + self.a) % ADLER_MODULUS;
        }
    }

    /// Return the checksum as `b << 16 | a`.
    pub fn finish(&self) -> u32 {
        (self.b << 16) | self.a
    }
}

impl Default for Adler32 {
    fn default() -> Adler32 {
        Adler32::new()
    }
}

/// One-shot CRC-32 over a complete buffer.
pub fn crc32(data: &[u8]) -> u32 {
    let mut hasher = Crc32::new();
    hasher.update(data);
    hasher.finish()
}

/// One-shot Adler-32 over a complete buffer.
pub fn adler32(data: &[u8]) -> u32 {
    let mut hasher = Adler32::new();
    hasher.update(data);
    hasher.finish()
}

/// Format a checksum as eight lowercase hex digits.
pub fn to_hex(value: u32) -> String {
    format!("{:08x}", value)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHECK: &[u8] = b"123456789";

    #[test]
    fn crc32_matches_check_vector() {
        assert_eq!(crc32(CHECK), 0xCBF4_3926);
    }

    #[test]
    fn crc32_of_empty_input_is_zero() {
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn adler32_matches_check_vector() {
        assert_eq!(adler32(CHECK), 0x091E_01DE);
    }

    #[test]
    fn adler32_of_empty_input_is_one() {
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn chunked_updates_match_one_shot() {
        let data = b"streamed in three pieces";
        let mut crc = Crc32::new();
        for chunk in data.chunks(5) {
            crc.update(chunk);
        }
        let mut adler = Adler32::new();
        for chunk in data.chunks(5) {
            adler.update(chunk);
        }
        assert_eq!(crc.finish(), crc32(data));
        assert_eq!(adler.finish(), adler32(data));
    }

    #[test]
    fn hex_is_zero_padded() {
        assert_eq!(to_hex(0x1f), "0000001f");
        assert_eq!(to_hex(0), "00000000");
    }
}
