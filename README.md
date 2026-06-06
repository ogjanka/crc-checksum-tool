# crc-checksum-tool

CRC-32 and Adler-32 checksums for files, streamed in 64 KiB chunks so the
whole input never has to sit in memory. Rust standard library only, no
runtime dependencies.

## Quick start

```sh
cargo build --release
./target/release/crc samples/notes.txt --algo crc32
```

Verified against the canonical `123456789` check string:

```sh
printf '123456789' > check.bin
./target/release/crc check.bin
./target/release/crc check.bin --algo adler32
```

```text
cbf43926  check.bin
091e01de  check.bin
```

## Options

| Flag | Argument | Default | Purpose |
| --- | --- | --- | --- |
| `--algo` | `crc32` or `adler32` | `crc32` | Checksum family to apply |
| `--quiet` | none | off | Print only the digest |
| `-h`, `--help` | none | none | Print usage and exit 0 |

Positional arguments are the files to hash; at least one is required. Flags
and paths may be interleaved in any order.

Exit codes: `0` every file hashed, `1` at least one file could not be read,
`2` the command line was rejected.

## Output format

Each result is one line: the digest as eight lowercase hex digits, two spaces,
then the path exactly as it was given on the command line.

```sh
$ ./target/release/crc Cargo.toml src/main.rs --quiet
6d1b0f2c
8a37c0d1
```

With `--quiet` and several inputs the digests appear in argument order, so
pass a single file when the lines need to stay distinguishable.

## How it works

`src/checksum.rs` holds both digests. CRC-32 builds the reflected IEEE 802.3
lookup table once per state and folds one byte at a time; Adler-32 keeps the
two running sums modulo 65521. `src/main.rs` parses arguments, opens each
file, and feeds 64 KiB reads into whichever state was selected.

## Project layout

```text
Cargo.toml        manifest, no dependencies
src/lib.rs        library entry point
src/checksum.rs   CRC-32 and Adler-32 states
src/main.rs       argument parsing and file IO
```

## Development

```sh
cargo test
cargo check --all-targets
```

The unit tests inside `src/checksum.rs` pin the published check vectors and
confirm that chunked updates agree with one-shot calls.

## Limitations

CRC-32 and Adler-32 catch accidental corruption. Neither is a cryptographic
hash, and neither should be used to compare files from untrusted sources.

Licensed under MIT. Source: https://github.com/ogjanka/crc-checksum-tool
