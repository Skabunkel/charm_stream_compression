use crate::deflate;
use crate::shared::{crc32, read_u16_le, skip_c_string};
use crate::{CompressionError, DecompressionError};

/// Compresses `input` as an RFC 1952 gzip stream into `output` using `level`.
///
/// `level` must be in `0..=9`, matching gzip/zlib's public compression-level range. The output
/// buffer is cleared before writing. On failure, it is cleared again before the error is returned.
/// The input slice is never modified.
///
/// The gzip payload is encoded as raw DEFLATE and followed by CRC-32 and ISIZE trailer fields.
///
/// # Errors
///
/// Returns [`CompressionError::InvalidData`] if `level > 9`. Returns
/// [`CompressionError::OutputTooLarge`] if the destination buffer cannot reserve enough space for
/// the gzip header, DEFLATE payload, and trailer.
pub fn compress_gzip(
    input: &[u8],
    output: &mut Vec<u8>,
    level: u8,
) -> Result<(), CompressionError> {
    output.clear();
    if let Err(error) = compress_inner(input, output, level) {
        output.clear();
        return Err(error);
    }
    Ok(())
}

/// Decompresses `input` as an RFC 1952 gzip stream into `output`.
///
/// The output buffer is cleared before decoding. On failure, it is cleared again before the error
/// is returned. The input slice is never modified.
///
/// Optional gzip extra, file-name, comment, and header-CRC fields are skipped. The decoded payload
/// must match the CRC-32 and ISIZE trailer fields.
///
/// # Errors
///
/// Returns [`DecompressionError`] when the stream is truncated, malformed, has an invalid trailer,
/// or contains invalid DEFLATE data.
pub fn decompress_gzip(input: &[u8], output: &mut Vec<u8>) -> Result<(), DecompressionError> {
    output.clear();
    if let Err(error) = decompress_inner(input, output) {
        output.clear();
        return Err(error);
    }
    Ok(())
}

fn compress_inner(input: &[u8], output: &mut Vec<u8>, level: u8) -> Result<(), CompressionError> {
    let mut payload = Vec::new();
    deflate::compress_deflate(input, &mut payload, level)?;
    output
        .try_reserve(
            10usize
                .checked_add(payload.len())
                .and_then(|n| n.checked_add(8))
                .ok_or(CompressionError::OutputTooLarge)?,
        )
        .map_err(|_| CompressionError::OutputTooLarge)?;
    output.extend_from_slice(&[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, gzip_xfl(level)?, 255]);
    output.extend_from_slice(&payload);
    output.extend_from_slice(&crc32(input).to_le_bytes());
    output.extend_from_slice(&(input.len() as u32).to_le_bytes());
    Ok(())
}

fn gzip_xfl(level: u8) -> Result<u8, CompressionError> {
    match level {
        0 | 1 => Ok(4),
        2..=8 => Ok(0),
        9 => Ok(2),
        _ => Err(CompressionError::InvalidData),
    }
}

fn decompress_inner(input: &[u8], output: &mut Vec<u8>) -> Result<(), DecompressionError> {
    if input.len() < 18 {
        return Err(DecompressionError::UnexpectedEof);
    }
    if input[0] != 0x1f || input[1] != 0x8b || input[2] != 8 {
        return Err(DecompressionError::InvalidData);
    }
    let flags = input[3];
    if flags & 0xe0 != 0 {
        return Err(DecompressionError::InvalidData);
    }

    let mut offset = 10usize;
    if flags & 0x04 != 0 {
        let len = read_u16_le(input, offset)? as usize;
        offset = offset
            .checked_add(2)
            .and_then(|n| n.checked_add(len))
            .ok_or(DecompressionError::UnexpectedEof)?;
        if offset > input.len() {
            return Err(DecompressionError::UnexpectedEof);
        }
    }
    if flags & 0x08 != 0 {
        offset = skip_c_string(input, offset)?;
    }
    if flags & 0x10 != 0 {
        offset = skip_c_string(input, offset)?;
    }
    if flags & 0x02 != 0 {
        offset = offset
            .checked_add(2)
            .ok_or(DecompressionError::UnexpectedEof)?;
        if offset > input.len() {
            return Err(DecompressionError::UnexpectedEof);
        }
    }
    if offset + 8 > input.len() {
        return Err(DecompressionError::UnexpectedEof);
    }

    let payload_end = input.len() - 8;
    if offset > payload_end {
        return Err(DecompressionError::UnexpectedEof);
    }
    deflate::inflate_raw(&input[offset..payload_end], output)?;
    let expected_crc = u32::from_le_bytes([
        input[payload_end],
        input[payload_end + 1],
        input[payload_end + 2],
        input[payload_end + 3],
    ]);
    let expected_size = u32::from_le_bytes([
        input[payload_end + 4],
        input[payload_end + 5],
        input[payload_end + 6],
        input[payload_end + 7],
    ]);
    if crc32(output) != expected_crc || output.len() as u32 != expected_size {
        return Err(DecompressionError::InvalidData);
    }
    Ok(())
}
