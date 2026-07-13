# eip55-checksum

EIP-55 checksum casing for Ethereum addresses. Std-only Rust, no dependencies.

## Quick start

```sh
cargo build --release
./target/release/eip55-checksum checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

Output:

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

Verify a mixed-case address:

```sh
./target/release/eip55-checksum verify 0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

```text
ok
```

## Commands

| Command | Input | Output |
| --- | --- | --- |
| `checksum` | one `0x` address | EIP-55 form |
| `verify` | one `0x` address | `ok`, `not checksummed`, or an error |
| `batch` | stdin, one address per line | one checksummed address per line |

`verify` exits 0 on a match, 1 on a mismatch, and 2 on malformed input. Lowercase and uppercase-only addresses return `not checksummed`; EIP-55 only defines mixed-case checksums.

## Flags

| Flag | Behavior |
| --- | --- |
| `-h`, `--help` | print usage |
| `--` | no special handling; quote addresses if needed |

There are no environment variables, config files, or network calls.

## Batch example

```sh
printf '0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359\n0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed\n' | ./target/release/eip55-checksum batch
```

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed
```

## Tests

```sh
cargo test
```

The Keccak-256 core, parser, checksum, verification, and CLI paths are covered by inline unit tests.
