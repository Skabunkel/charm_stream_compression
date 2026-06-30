use crate::{CompressionError, DecompressionError};

const MAX_BITS: u8 = 15;
const LENGTH_BASE: [usize; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [usize; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CL_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];
const STORED_BLOCK_LIMIT: usize = u16::MAX as usize;

/// Compresses `input` as a raw DEFLATE stream into `output` using `level`.
///
/// `level` must be in `0..=9`, matching zlib's public compression-level range. The output buffer
/// is cleared before writing. On failure, it is cleared again before the error is returned. The
/// input slice is never modified.
///
/// The current pure-Rust encoder emits standards-compliant stored DEFLATE blocks for every valid
/// level. The level is validated now so higher-compression modes can be implemented without another
/// API break.
///
/// # Errors
///
/// Returns [`CompressionError::InvalidData`] if `level > 9`. Returns
/// [`CompressionError::OutputTooLarge`] if the destination buffer cannot reserve enough space for
/// the stored blocks.
pub fn compress_deflate(
    input: &[u8],
    output: &mut Vec<u8>,
    level: u8,
) -> Result<(), CompressionError> {
    output.clear();
    if level > 9 {
        output.clear();
        return Err(CompressionError::InvalidData);
    }
    if let Err(error) = compress_stored(input, output) {
        output.clear();
        return Err(error);
    }
    Ok(())
}

/// Decompresses `input` as a raw DEFLATE stream into `output`.
///
/// The output buffer is cleared before decoding. On failure, it is cleared again before the error
/// is returned. The input slice is never modified.
///
/// Stored blocks, fixed-Huffman blocks, and dynamic-Huffman blocks are supported.
///
/// # Errors
///
/// Returns [`DecompressionError`] when the stream is truncated, malformed, uses an invalid
/// backreference, or would require an output allocation that cannot be reserved.
pub fn decompress_deflate(input: &[u8], output: &mut Vec<u8>) -> Result<(), DecompressionError> {
    output.clear();
    if let Err(error) = inflate_raw(input, output) {
        output.clear();
        return Err(error);
    }
    Ok(())
}

/// Writes raw DEFLATE stored blocks into `output` without clearing it first.
///
/// Container encoders use this to append a DEFLATE payload after their format header.
pub(crate) fn compress_stored(input: &[u8], output: &mut Vec<u8>) -> Result<(), CompressionError> {
    let block_count = input.len().max(1).div_ceil(STORED_BLOCK_LIMIT);
    let overhead = block_count
        .checked_mul(5)
        .ok_or(CompressionError::OutputTooLarge)?;
    output
        .try_reserve(
            input
                .len()
                .checked_add(overhead)
                .ok_or(CompressionError::OutputTooLarge)?,
        )
        .map_err(|_| CompressionError::OutputTooLarge)?;

    if input.is_empty() {
        write_stored_block(output, true, &[]);
        return Ok(());
    }

    for (index, chunk) in input.chunks(STORED_BLOCK_LIMIT).enumerate() {
        let final_block = index + 1 == block_count;
        write_stored_block(output, final_block, chunk);
    }
    Ok(())
}

/// Inflates a raw DEFLATE stream into `output` without clearing it first.
///
/// Container decoders use this after parsing their format header and before validating trailers.
pub(crate) fn inflate_raw(input: &[u8], output: &mut Vec<u8>) -> Result<(), DecompressionError> {
    let mut reader = BitReader::new(input);
    loop {
        let final_block = reader.read_bits(1)? != 0;
        match reader.read_bits(2)? {
            0 => inflate_stored(&mut reader, output)?,
            1 => {
                let (litlen, dist) = fixed_trees()?;
                inflate_huffman(&mut reader, output, &litlen, &dist)?;
            }
            2 => {
                let (litlen, dist) = dynamic_trees(&mut reader)?;
                inflate_huffman(&mut reader, output, &litlen, &dist)?;
            }
            _ => return Err(DecompressionError::InvalidData),
        }
        if final_block {
            return Ok(());
        }
    }
}

fn write_stored_block(output: &mut Vec<u8>, final_block: bool, bytes: &[u8]) {
    output.push(u8::from(final_block));
    let len = bytes.len() as u16;
    output.extend_from_slice(&len.to_le_bytes());
    output.extend_from_slice(&(!len).to_le_bytes());
    output.extend_from_slice(bytes);
}

fn inflate_stored(
    reader: &mut BitReader<'_>,
    output: &mut Vec<u8>,
) -> Result<(), DecompressionError> {
    reader.align_to_byte();
    let len = reader.read_u16_le()?;
    let nlen = reader.read_u16_le()?;
    if len != !nlen {
        return Err(DecompressionError::InvalidData);
    }
    let bytes = reader.read_bytes(len as usize)?;
    output
        .try_reserve(bytes.len())
        .map_err(|_| DecompressionError::OutputTooLarge)?;
    output.extend_from_slice(bytes);
    Ok(())
}

fn inflate_huffman(
    reader: &mut BitReader<'_>,
    output: &mut Vec<u8>,
    litlen: &Huffman,
    dist: &Huffman,
) -> Result<(), DecompressionError> {
    loop {
        let symbol = litlen.decode(reader)?;
        match symbol {
            0..=255 => output.push(symbol as u8),
            256 => return Ok(()),
            257..=285 => {
                let index = symbol as usize - 257;
                let length = LENGTH_BASE[index] + reader.read_bits(LENGTH_EXTRA[index])? as usize;
                let dist_symbol = dist.decode(reader)? as usize;
                if dist_symbol >= DIST_BASE.len() {
                    return Err(DecompressionError::InvalidData);
                }
                let distance =
                    DIST_BASE[dist_symbol] + reader.read_bits(DIST_EXTRA[dist_symbol])? as usize;
                copy_previous(output, distance, length)?;
            }
            _ => return Err(DecompressionError::InvalidData),
        }
    }
}

fn dynamic_trees(reader: &mut BitReader<'_>) -> Result<(Huffman, Huffman), DecompressionError> {
    let hlit = reader.read_bits(5)? as usize + 257;
    let hdist = reader.read_bits(5)? as usize + 1;
    let hclen = reader.read_bits(4)? as usize + 4;

    let mut code_len_lengths = [0u8; 19];
    for order_index in 0..hclen {
        code_len_lengths[CL_ORDER[order_index]] = reader.read_bits(3)? as u8;
    }
    let code_len_tree = Huffman::from_lengths(&code_len_lengths)?;

    let total = hlit + hdist;
    let mut lengths = Vec::with_capacity(total);
    while lengths.len() < total {
        match code_len_tree.decode(reader)? {
            symbol @ 0..=15 => lengths.push(symbol as u8),
            16 => {
                let previous = *lengths.last().ok_or(DecompressionError::InvalidData)?;
                let repeat = reader.read_bits(2)? as usize + 3;
                repeat_code_length(&mut lengths, previous, repeat, total)?;
            }
            17 => {
                let repeat = reader.read_bits(3)? as usize + 3;
                repeat_code_length(&mut lengths, 0, repeat, total)?;
            }
            18 => {
                let repeat = reader.read_bits(7)? as usize + 11;
                repeat_code_length(&mut lengths, 0, repeat, total)?;
            }
            _ => return Err(DecompressionError::InvalidData),
        }
    }

    let lit_lengths = &lengths[..hlit];
    if lit_lengths.get(256).copied().unwrap_or(0) == 0 {
        return Err(DecompressionError::InvalidData);
    }
    let dist_lengths = &lengths[hlit..];
    Ok((
        Huffman::from_lengths(lit_lengths)?,
        Huffman::from_lengths(dist_lengths)?,
    ))
}

fn fixed_trees() -> Result<(Huffman, Huffman), DecompressionError> {
    let mut lit_lengths = [0u8; 288];
    lit_lengths[..=143].fill(8);
    lit_lengths[144..=255].fill(9);
    lit_lengths[256..=279].fill(7);
    lit_lengths[280..=287].fill(8);
    let dist_lengths = [5u8; 32];
    Ok((
        Huffman::from_lengths(&lit_lengths)?,
        Huffman::from_lengths(&dist_lengths)?,
    ))
}

fn repeat_code_length(
    lengths: &mut Vec<u8>,
    value: u8,
    repeat: usize,
    total: usize,
) -> Result<(), DecompressionError> {
    if lengths.len() + repeat > total {
        return Err(DecompressionError::InvalidData);
    }
    lengths.resize(lengths.len() + repeat, value);
    Ok(())
}

fn copy_previous(
    output: &mut Vec<u8>,
    distance: usize,
    length: usize,
) -> Result<(), DecompressionError> {
    if distance == 0 || distance > output.len() {
        return Err(DecompressionError::InvalidData);
    }
    output
        .try_reserve(length)
        .map_err(|_| DecompressionError::OutputTooLarge)?;
    let start = output.len() - distance;
    for index in 0..length {
        let byte = output[start + index % distance];
        output.push(byte);
    }
    Ok(())
}

#[derive(Clone)]
struct Huffman {
    entries: Vec<HuffmanEntry>,
}

#[derive(Clone)]
struct HuffmanEntry {
    code: u16,
    len: u8,
    symbol: u16,
}

impl Huffman {
    fn from_lengths(lengths: &[u8]) -> Result<Self, DecompressionError> {
        let mut counts = [0u16; MAX_BITS as usize + 1];
        for &len in lengths {
            if len > MAX_BITS {
                return Err(DecompressionError::InvalidData);
            }
            if len != 0 {
                counts[len as usize] += 1;
            }
        }

        let mut left = 1i32;
        for &count in counts.iter().skip(1) {
            left = (left << 1) - count as i32;
            if left < 0 {
                return Err(DecompressionError::InvalidData);
            }
        }

        let mut next_code = [0u16; MAX_BITS as usize + 1];
        let mut code = 0u16;
        for bits in 1..=MAX_BITS as usize {
            code = (code + counts[bits - 1]) << 1;
            next_code[bits] = code;
        }

        let mut entries = Vec::new();
        for (symbol, &len) in lengths.iter().enumerate() {
            if len == 0 {
                continue;
            }
            let canonical = next_code[len as usize];
            next_code[len as usize] += 1;
            entries.push(HuffmanEntry {
                code: reverse_bits(canonical, len),
                len,
                symbol: symbol as u16,
            });
        }
        if entries.is_empty() {
            return Err(DecompressionError::InvalidData);
        }
        entries.sort_by_key(|entry| (entry.len, entry.code));
        Ok(Self { entries })
    }

    fn decode(&self, reader: &mut BitReader<'_>) -> Result<u16, DecompressionError> {
        let mut code = 0u16;
        for len in 1..=MAX_BITS {
            code |= (reader.read_bits(1)? as u16) << (len - 1);
            for entry in &self.entries {
                if entry.len == len && entry.code == code {
                    return Ok(entry.symbol);
                }
            }
        }
        Err(DecompressionError::InvalidData)
    }
}

struct BitReader<'a> {
    input: &'a [u8],
    byte: usize,
    bit: u8,
}

impl<'a> BitReader<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self {
            input,
            byte: 0,
            bit: 0,
        }
    }

    fn read_bits(&mut self, count: u8) -> Result<u32, DecompressionError> {
        let mut value = 0u32;
        for shift in 0..count {
            if self.byte >= self.input.len() {
                return Err(DecompressionError::UnexpectedEof);
            }
            let bit = (self.input[self.byte] >> self.bit) & 1;
            value |= u32::from(bit) << shift;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.byte += 1;
            }
        }
        Ok(value)
    }

    fn align_to_byte(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.byte += 1;
        }
    }

    fn read_u16_le(&mut self) -> Result<u16, DecompressionError> {
        self.align_to_byte();
        let bytes = self.read_bytes(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], DecompressionError> {
        if self.bit != 0 {
            return Err(DecompressionError::InvalidData);
        }
        let end = self
            .byte
            .checked_add(len)
            .ok_or(DecompressionError::UnexpectedEof)?;
        if end > self.input.len() {
            return Err(DecompressionError::UnexpectedEof);
        }
        let bytes = &self.input[self.byte..end];
        self.byte = end;
        Ok(bytes)
    }
}

fn reverse_bits(mut value: u16, len: u8) -> u16 {
    let mut reversed = 0u16;
    for _ in 0..len {
        reversed = (reversed << 1) | (value & 1);
        value >>= 1;
    }
    reversed
}
