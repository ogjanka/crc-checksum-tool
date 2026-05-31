//! Checksum primitives shared by the `crc` command line tool.
//!
//! The crate exposes streaming CRC-32 and Adler-32 states plus one-shot
//! helpers, so both the binary and downstream callers can hash files in
//! fixed size chunks.

pub mod checksum;
