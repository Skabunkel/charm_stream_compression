use crate::deflate;
use crate::shared::adler32;
use crate::{CompressionError, DecompressionError};

/// Compresses `input` as an RFC 1950 zlib stream into `output`.
///
/// The output buffer is cleared before writing. On failure, it is cleared again before the error is
/// returned. The input slice is never modified.
///
/// The zlib payload is encoded as stored raw DEFLATE blocks and followed by an Adler-32 checksum.
///
/// # Errors
///
/// Returns [`CompressionError::OutputTooLarge`] if the destination buffer cannot reserve enough
/// space for the zlib header, DEFLATE payload, and trailer.
pub fn compress_zlib(input: &[u8], output: &mut Vec<u8>) -> Result<(), CompressionError> {
    output.clear();
    if let Err(error) = compress_inner(input, output) {
        output.clear();
        return Err(error);
    }
    Ok(())
}

/// Decompresses `input` as an RFC 1950 zlib stream into `output`.
///
/// The output buffer is cleared before decoding. On failure, it is cleared again before the error
/// is returned. The input slice is never modified.
///
/// The zlib header is validated, preset dictionaries are rejected, and the Adler-32 trailer must
/// match the decoded bytes.
///
/// # Errors
///
/// Returns [`DecompressionError`] when the stream is truncated, malformed, uses a preset
/// dictionary, has an invalid checksum, or contains invalid DEFLATE data.
pub fn decompress_zlib(input: &[u8], output: &mut Vec<u8>) -> Result<(), DecompressionError> {
    output.clear();
    if let Err(error) = decompress_inner(input, output) {
        output.clear();
        return Err(error);
    }
    Ok(())
}

fn compress_inner(input: &[u8], output: &mut Vec<u8>) -> Result<(), CompressionError> {
    output
        .try_reserve(input.len().saturating_add(10))
        .map_err(|_| CompressionError::OutputTooLarge)?;
    output.extend_from_slice(&[0x78, 0x01]);
    deflate::compress_stored(input, output)?;
    output.extend_from_slice(&adler32(input).to_be_bytes());
    Ok(())
}

fn decompress_inner(input: &[u8], output: &mut Vec<u8>) -> Result<(), DecompressionError> {
    if input.len() < 6 {
        return Err(DecompressionError::UnexpectedEof);
    }
    let cmf = input[0];
    let flg = input[1];
    if cmf & 0x0f != 8 || cmf >> 4 > 7 {
        return Err(DecompressionError::InvalidData);
    }
    if !u16::from_be_bytes([cmf, flg]).is_multiple_of(31) {
        return Err(DecompressionError::InvalidData);
    }
    if flg & 0x20 != 0 {
        return Err(DecompressionError::Unsupported);
    }

    let payload_end = input.len() - 4;
    deflate::inflate_raw(&input[2..payload_end], output)?;
    let expected = u32::from_be_bytes([
        input[payload_end],
        input[payload_end + 1],
        input[payload_end + 2],
        input[payload_end + 3],
    ]);
    if adler32(output) != expected {
        return Err(DecompressionError::InvalidData);
    }
    Ok(())
}
