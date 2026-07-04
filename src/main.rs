use std::env;
use std::fmt;
use std::io::{self, BufRead};

const HEX: &[u8; 16] = b"0123456789abcdef";

#[derive(Debug, Clone, PartialEq, Eq)]
enum AddressError {
    MissingPrefix,
    BadLength(usize),
    BadHex(char),
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::MissingPrefix => write!(f, "address must start with 0x"),
            AddressError::BadLength(n) => write!(f, "address body must be 40 hex chars, got {n}"),
            AddressError::BadHex(c) => write!(f, "invalid hex character: {c}"),
        }
    }
}

impl std::error::Error for AddressError {}

fn parse_address(input: &str) -> Result<[u8; 20], AddressError> {
    let body = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .ok_or(AddressError::MissingPrefix)?;
    if body.len() != 40 {
        return Err(AddressError::BadLength(body.len()));
    }
    let mut out = [0u8; 20];
    for (i, chunk) in body.as_bytes().chunks_exact(2).enumerate() {
        let hi = hex_val(chunk[0] as char)?;
        let lo = hex_val(chunk[1] as char)?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_val(c: char) -> Result<u8, AddressError> {
    match c {
        '0'..='9' => Ok(c as u8 - b'0'),
        'a'..='f' => Ok(c as u8 - b'a' + 10),
        'A'..='F' => Ok(c as u8 - b'A' + 10),
        _ => Err(AddressError::BadHex(c)),
    }
}

fn to_lower_hex(bytes: &[u8; 20]) -> String {
    let mut s = String::with_capacity(40);
    for b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

fn checksum(bytes: &[u8; 20]) -> String {
    let lower = to_lower_hex(bytes);
    let hash = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");
    for (i, ch) in lower.chars().enumerate() {
        let nibble = if i % 2 == 0 {
            hash[i / 2] >> 4
        } else {
            hash[i / 2] & 0x0f
        };
        if ch.is_ascii_alphabetic() && nibble >= 8 {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn checksum_str(input: &str) -> Result<String, AddressError> {
    Ok(checksum(&parse_address(input)?))
}

fn verify_checksum(input: &str) -> Result<bool, AddressError> {
    let body = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .ok_or(AddressError::MissingPrefix)?;
    if body.len() != 40 {
        return Err(AddressError::BadLength(body.len()));
    }
    let has_upper = body.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = body.chars().any(|c| c.is_ascii_lowercase());
    if !has_upper || !has_lower {
        return Ok(false);
    }
    let bytes = parse_address(input)?;
    let candidate = format!("0x{}", body);
    Ok(checksum(&bytes) == candidate)
}

fn keccak256(data: &[u8]) -> [u8; 32] {
    const RATE: usize = 136;
    let mut state = [0u64; 25];
    let mut offset = 0;
    while offset + RATE <= data.len() {
        for lane in 0..RATE / 8 {
            state[lane] ^= load64(&data[offset + lane * 8..offset + lane * 8 + 8]);
        }
        keccak_f(&mut state);
        offset += RATE;
    }
    let mut block = [0u8; RATE];
    let tail = &data[offset..];
    block[..tail.len()].copy_from_slice(tail);
    block[tail.len()] ^= 0x01;
    block[RATE - 1] ^= 0x80;
    for lane in 0..RATE / 8 {
        state[lane] ^= load64(&block[lane * 8..lane * 8 + 8]);
    }
    keccak_f(&mut state);
    let mut out = [0u8; 32];
    for lane in 0..4 {
        out[lane * 8..lane * 8 + 8].copy_from_slice(&state[lane].to_le_bytes());
    }
    out
}

fn load64(chunk: &[u8]) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(chunk);
    u64::from_le_bytes(bytes)
}

fn keccak_f(state: &mut [u64; 25]) {
    const RC: [u64; 24] = [
        0x0000000000000001,
        0x0000000000008082,
        0x800000000000808a,
        0x8000000080008000,
        0x000000000000808b,
        0x0000000080000001,
        0x8000000080008081,
        0x8000000000008009,
        0x000000000000008a,
        0x0000000000000088,
        0x0000000080008009,
        0x000000008000000a,
        0x000000008000808b,
        0x800000000000008b,
        0x8000000000008089,
        0x8000000000008003,
        0x8000000000008002,
        0x8000000000000080,
        0x000000000000800a,
        0x800000008000000a,
        0x8000000080008081,
        0x8000000000008080,
        0x0000000080000001,
        0x8000000080008008,
    ];
    const ROTC: [u32; 25] = [
        0, 1, 62, 28, 27,
        36, 44, 6, 55, 20,
        3, 10, 43, 25, 39,
        41, 45, 15, 21, 8,
        18, 2, 61, 56, 14,
    ];
    for round in 0..24 {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }
        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                state[x + 5 * y] ^= d;
            }
        }
        let mut b = [0u64; 25];
        for x in 0..5 {
            for y in 0..5 {
                b[y + 5 * ((2 * x + 3 * y) % 5)] = state[x + 5 * y].rotate_left(ROTC[x + 5 * y]);
            }
        }
        for x in 0..5 {
            for y in 0..5 {
                state[x + 5 * y] = b[x + 5 * y] ^ ((!b[(x + 1) % 5 + 5 * y]) & b[(x + 2) % 5 + 5 * y]);
            }
        }
        state[0] ^= RC[round];
    }
}

fn usage() {
    println!("usage:");
    println!("  checksum <address>");
    println!("  verify <address>");
    println!("  batch");
    println!();
    println!("addresses are 0x-prefixed 20-byte hex values");
}

fn run() -> i32 {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        return 2;
    }
    match args[0].as_str() {
        "-h" | "--help" => {
            usage();
            0
        }
        "checksum" => {
            if args.len() != 2 {
                usage();
                return 2;
            }
            match checksum_str(&args[1]) {
                Ok(value) => {
                    println!("{value}");
                    0
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    2
                }
            }
        }
        "verify" => {
            if args.len() != 2 {
                usage();
                return 2;
            }
            match verify_checksum(&args[1]) {
                Ok(true) => {
                    println!("ok");
                    0
                }
                Ok(false) => {
                    println!("not checksummed");
                    1
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    2
                }
            }
        }
        "batch" => {
            if args.len() != 1 {
                usage();
                return 2;
            }
            let stdin = io::stdin();
            let mut failures = 0usize;
            for line in stdin.lock().lines() {
                let line = match line {
                    Ok(value) => value,
                    Err(err) => {
                        eprintln!("error: {err}");
                        return 2;
                    }
                };
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                match checksum_str(trimmed) {
                    Ok(value) => println!("{value}"),
                    Err(err) => {
                        eprintln!("{trimmed}: {err}");
                        failures += 1;
                    }
                }
            }
            if failures == 0 { 0 } else { 1 }
        }
        other => {
            eprintln!("unknown command: {other}");
            usage();
            2
        }
    }
}

fn main() {
    std::process::exit(run());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes_to_hex(bytes: &[u8]) -> String {
        let mut s = String::new();
        for b in bytes {
            s.push_str(&format!("{:02x}", b));
        }
        s
    }

    #[test]
    fn parses_prefixed_address() {
        let bytes = parse_address("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap();
        assert_eq!(bytes[0], 0xfb);
        assert_eq!(bytes[19], 0x59);
    }

    #[test]
    fn rejects_short_address() {
        assert_eq!(parse_address("0x1234"), Err(AddressError::BadLength(4)));
    }

    #[test]
    fn rejects_non_hex() {
        assert_eq!(
            parse_address("0xzz6916095ca1df60bb79ce92ce3ea74c37c5d359"),
            Err(AddressError::BadHex('z'))
        );
    }

    #[test]
    fn checksum_matches_known_vector() {
        let out = checksum_str("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap();
        assert_eq!(out, "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359");
    }

    #[test]
    fn verify_accepts_known_vector() {
        assert!(verify_checksum("0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359").unwrap());
    }

    #[test]
    fn verify_rejects_wrong_case() {
        assert!(!verify_checksum("0xFB6916095ca1df60bB79Ce92cE3Ea74c37c5d359").unwrap());
    }

    #[test]
    fn lowercase_is_not_a_checksum() {
        assert!(!verify_checksum("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap());
    }

    #[test]
    fn keccak_empty_vector() {
        let digest = keccak256(b"");
        assert_eq!(
            bytes_to_hex(&digest),
            "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
        );
    }

    #[test]
    fn checksum_roundtrip() {
        let original = parse_address("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap();
        let text = checksum(&original);
        assert_eq!(parse_address(&text).unwrap(), original);
    }
}
