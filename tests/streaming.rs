//! Integration coverage for digests fed in uneven chunks.

use crc_tool::checksum::{adler32, crc32, Adler32, Crc32};

fn sample() -> Vec<u8> {
    (0..100_000u32).map(|n| (n % 251) as u8).collect()
}

#[test]
fn crc32_streaming_matches_one_shot() {
    let data = sample();
    for width in [1usize, 7, 64, 4096] {
        let mut state = Crc32::new();
        for chunk in data.chunks(width) {
            state.update(chunk);
        }
        assert_eq!(state.finish(), crc32(&data), "chunk width {}", width);
    }
}

#[test]
fn adler32_streaming_matches_one_shot() {
    let data = sample();
    for width in [1usize, 13, 512, 8192] {
        let mut state = Adler32::new();
        for chunk in data.chunks(width) {
            state.update(chunk);
        }
        assert_eq!(state.finish(), adler32(&data), "chunk width {}", width);
    }
}

#[test]
fn repeated_updates_accumulate() {
    let mut state = Adler32::new();
    state.update(b"1234");
    state.update(b"56789");
    assert_eq!(state.finish(), adler32(b"123456789"));
}
