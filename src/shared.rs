use core::fmt;

/// Errors shared by all compression algorithms in this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionError {
    /// Expanding the compressed output buffer would overflow addressable memory.
    OutputTooLarge,
    /// The input requests a valid feature that this crate intentionally does not implement.
    Unsupported,
    /// The input is structurally invalid for the selected algorithm.
    InvalidData,
}

impl fmt::Display for CompressionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutputTooLarge => f.write_str("compressed output is too large"),
            Self::Unsupported => f.write_str("unsupported compression feature"),
            Self::InvalidData => f.write_str("invalid compression input"),
        }
    }
}

impl std::error::Error for CompressionError {}

/// Errors shared by all decompression algorithms in this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecompressionError {
    /// The input ended before a complete stream, block, header, or checksum could be read.
    UnexpectedEof,
    /// The input is structurally invalid for the selected algorithm.
    InvalidData,
    /// The input requests a valid feature that this crate intentionally does not implement.
    Unsupported,
    /// Expanding the decompressed output buffer would overflow addressable memory.
    OutputTooLarge,
}

impl fmt::Display for DecompressionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => f.write_str("unexpected end of compressed input"),
            Self::InvalidData => f.write_str("invalid compressed data"),
            Self::Unsupported => f.write_str("unsupported compressed data feature"),
            Self::OutputTooLarge => f.write_str("decompressed output is too large"),
        }
    }
}

impl std::error::Error for DecompressionError {}

pub(crate) fn read_u16_le(input: &[u8], offset: usize) -> Result<u16, DecompressionError> {
    if offset + 2 > input.len() {
        return Err(DecompressionError::UnexpectedEof);
    }
    Ok(u16::from_le_bytes([input[offset], input[offset + 1]]))
}

pub(crate) fn skip_c_string(input: &[u8], mut offset: usize) -> Result<usize, DecompressionError> {
    while offset < input.len() {
        offset += 1;
        if input[offset - 1] == 0 {
            return Ok(offset);
        }
    }
    Err(DecompressionError::UnexpectedEof)
}

pub(crate) fn adler32(bytes: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in bytes {
        a = (a + u32::from(byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}
