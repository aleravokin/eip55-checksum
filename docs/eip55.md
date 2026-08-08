# EIP-55 notes

EIP-55 mixes case using the Keccak-256 hash of the lowercase address body.

## Algorithm

1. Strip `0x`.
2. Lowercase all hex letters.
3. Hash the 40-byte lowercase ASCII string with Keccak-256.
4. For each hex character, read the matching hash nibble.
5. Uppercase the character when it is a letter and the nibble is 8 or higher.

The prefix stays `0x`. The address body remains 40 characters.

## Vectors

| Input | Checksum |
| --- | --- |
| `0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359` | `0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359` |
| `0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed` | `0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed` |

All-lowercase and all-uppercase forms are valid hex but are not mixed-case checksums.
