//! `crc` command line front end: hash files with CRC-32 or Adler-32.

use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

use crc_tool::checksum::{to_hex, Adler32, Crc32};

const CHUNK_SIZE: usize = 64 * 1024;

const USAGE: &str = "\
usage: crc [options] <file>...

options:
  --algo <crc32|adler32>  checksum algorithm, defaults to crc32
  --quiet                 print the digest without the file name
  -h, --help              print this message and exit";

#[derive(Clone, Copy)]
enum Algo {
    Crc32,
    Adler32,
}

impl Algo {
    fn parse(raw: &str) -> Option<Algo> {
        match raw {
            "crc32" => Some(Algo::Crc32),
            "adler32" => Some(Algo::Adler32),
            _ => None,
        }
    }
}

enum Hasher {
    Crc(Crc32),
    Adler(Adler32),
}

impl Hasher {
    fn new(algo: Algo) -> Hasher {
        match algo {
            Algo::Crc32 => Hasher::Crc(Crc32::new()),
            Algo::Adler32 => Hasher::Adler(Adler32::new()),
        }
    }

    fn update(&mut self, data: &[u8]) {
        match self {
            Hasher::Crc(state) => state.update(data),
            Hasher::Adler(state) => state.update(data),
        }
    }

    fn finish(&self) -> u32 {
        match self {
            Hasher::Crc(state) => state.finish(),
            Hasher::Adler(state) => state.finish(),
        }
    }
}

struct Options {
    algo: Algo,
    quiet: bool,
    files: Vec<String>,
}

enum Parsed {
    Run(Options),
    Help,
}

fn parse_args<I>(mut args: I) -> Result<Parsed, String>
where
    I: Iterator<Item = String>,
{
    let mut algo = Algo::Crc32;
    let mut quiet = false;
    let mut files: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Parsed::Help),
            "--quiet" => quiet = true,
            "--algo" => {
                let value = args.next().ok_or("--algo needs a value")?;
                algo = Algo::parse(&value)
                    .ok_or_else(|| format!("unknown algorithm: {}", value))?;
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option: {}", other));
            }
            path => files.push(path.to_string()),
        }
    }

    if files.is_empty() {
        return Err("no input files".to_string());
    }

    Ok(Parsed::Run(Options { algo, quiet, files }))
}

fn digest(path: &str, algo: Algo) -> io::Result<u32> {
    let mut file = File::open(path)?;
    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut hasher = Hasher::new(algo);
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finish())
}

fn run(options: &Options) -> ExitCode {
    let mut code = ExitCode::SUCCESS;
    for path in &options.files {
        match digest(path, options.algo) {
            Ok(sum) => {
                if options.quiet {
                    println!("{}", to_hex(sum));
                } else {
                    println!("{}  {}", to_hex(sum), path);
                }
            }
            Err(error) => {
                eprintln!("crc: {}: {}", path, error);
                code = ExitCode::from(1);
            }
        }
    }
    code
}

fn main() -> ExitCode {
    match parse_args(env::args().skip(1)) {
        Ok(Parsed::Help) => {
            println!("{}", USAGE);
            ExitCode::SUCCESS
        }
        Ok(Parsed::Run(options)) => run(&options),
        Err(message) => {
            eprintln!("crc: {}", message);
            eprintln!("{}", USAGE);
            ExitCode::from(2)
        }
    }
}
