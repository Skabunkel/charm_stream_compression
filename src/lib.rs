//! Pure-Rust compression and decompression helpers.
//!
//! The crate exposes small, dependency-free implementations for raw DEFLATE, zlib, and gzip.
//! All public APIs write into caller-owned output buffers instead of returning newly allocated
//! vectors. Compression currently emits valid stored DEFLATE blocks; decompression handles stored,
//! fixed-Huffman, and dynamic-Huffman DEFLATE streams.
//!
//! # Buffer contract
//!
//! Public functions never mutate the input slice. They clear the output buffer before work begins,
//! and clear it again if an error is returned so callers do not observe partial output as a valid
//! result.

mod shared;

/// Raw DEFLATE compression and decompression.
pub mod deflate;
/// gzip container compression and decompression.
pub mod gzip;
/// zlib container compression and decompression.
pub mod zlib;

/// Shared compression and decompression error types.
pub use shared::{CompressionError, DecompressionError};

/// Compresses bytes as a raw DEFLATE stream.
pub use deflate::compress_deflate;
/// Decompresses bytes from a raw DEFLATE stream.
pub use deflate::decompress_deflate;
/// Compresses bytes as an RFC 1952 gzip stream.
pub use gzip::compress_gzip;
/// Decompresses bytes from an RFC 1952 gzip stream.
pub use gzip::decompress_gzip;
/// Compresses bytes as an RFC 1950 zlib stream.
pub use zlib::compress_zlib;
/// Decompresses bytes from an RFC 1950 zlib stream.
pub use zlib::decompress_zlib;

#[cfg(kani)]
mod proofs {
    use super::*;

    fn prove_deflate_roundtrip<const N: usize>() {
        let input: [u8; N] = kani::any();
        let mut compressed = Vec::new();
        let mut output = Vec::new();

        compress_deflate(&input, &mut compressed, 6).unwrap();
        decompress_deflate(&compressed, &mut output).unwrap();

        assert_eq!(output.as_slice(), input.as_slice());
    }

    fn prove_zlib_roundtrip<const N: usize>() {
        let input: [u8; N] = kani::any();
        let mut compressed = Vec::new();
        let mut output = Vec::new();

        compress_zlib(&input, &mut compressed, 6).unwrap();
        decompress_zlib(&compressed, &mut output).unwrap();

        assert_eq!(output.as_slice(), input.as_slice());
    }

    fn prove_gzip_roundtrip<const N: usize>() {
        let input: [u8; N] = kani::any();
        let mut compressed = Vec::new();
        let mut output = Vec::new();

        compress_gzip(&input, &mut compressed, 6).unwrap();
        decompress_gzip(&compressed, &mut output).unwrap();

        assert_eq!(output.as_slice(), input.as_slice());
    }

    #[kani::proof]
    #[kani::unwind(32)]
    fn deflate_roundtrip_empty() {
        prove_deflate_roundtrip::<0>();
    }

    #[kani::proof]
    #[kani::unwind(64)]
    fn deflate_roundtrip_one_byte() {
        prove_deflate_roundtrip::<1>();
    }

    #[kani::proof]
    #[kani::unwind(128)]
    fn deflate_roundtrip_eight_bytes() {
        prove_deflate_roundtrip::<8>();
    }

    #[kani::proof]
    #[kani::unwind(32)]
    fn zlib_roundtrip_empty() {
        prove_zlib_roundtrip::<0>();
    }

    #[kani::proof]
    #[kani::unwind(96)]
    fn zlib_roundtrip_four_bytes() {
        prove_zlib_roundtrip::<4>();
    }

    #[kani::proof]
    #[kani::unwind(160)]
    fn zlib_roundtrip_eight_bytes() {
        prove_zlib_roundtrip::<8>();
    }

    #[kani::proof]
    #[kani::unwind(32)]
    fn gzip_roundtrip_empty() {
        prove_gzip_roundtrip::<0>();
    }

    #[kani::proof]
    #[kani::unwind(128)]
    fn gzip_roundtrip_four_bytes() {
        prove_gzip_roundtrip::<4>();
    }

    #[kani::proof]
    #[kani::unwind(192)]
    fn gzip_roundtrip_eight_bytes() {
        prove_gzip_roundtrip::<8>();
    }

    #[kani::proof]
    #[kani::unwind(16)]
    fn invalid_deflate_clears_output() {
        let input = [0xff, 0xff];
        let mut output = vec![1, 2, 3];

        assert!(decompress_deflate(&input, &mut output).is_err());
        assert!(output.is_empty());
    }

    #[kani::proof]
    #[kani::unwind(16)]
    fn invalid_zlib_header_clears_output() {
        let input = [0x78, 0x02, 1, 0, 0, 255, 255, 0, 0, 0, 1];
        let mut output = vec![1, 2, 3];

        assert_eq!(
            decompress_zlib(&input, &mut output),
            Err(DecompressionError::InvalidData)
        );
        assert!(output.is_empty());
    }

    #[kani::proof]
    #[kani::unwind(16)]
    fn invalid_gzip_method_clears_output() {
        let input = [
            0x1f, 0x8b, 0, 0, 0, 0, 0, 0, 0, 255, 1, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let mut output = vec![1, 2, 3];

        assert_eq!(
            decompress_gzip(&input, &mut output),
            Err(DecompressionError::InvalidData)
        );
        assert!(output.is_empty());
    }
}
