# Keccak-256 notes

This crate implements Keccak-256 directly so the binary has no dependencies.

## Parameters

- Rate: 136 bytes
- Capacity: 512 bits
- Output: 256 bits
- Padding: Keccak `pad10*1`, domain byte `0x01`

## Scope

The implementation is used only for EIP-55 casing. It is not a general-purpose
cryptography library and does not expose streaming input.

The inline test suite checks the empty-string digest:

`c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470`
