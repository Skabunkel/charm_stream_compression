use charm_stream_compression::{DecompressionError, zlib};

#[test]
fn compress_writes_valid_zlib_header_stored_deflate_and_adler32() {
    let mut input = b"hello".to_vec();
    let mut compressed = Vec::new();

    zlib::compress_zlib(&mut input, &mut compressed, 0).unwrap();

    assert_eq!(input, b"hello");
    assert_eq!(
        compressed,
        vec![
            0x78, 0x01, 1, 5, 0, 250, 255, b'h', b'e', b'l', b'l', b'o', 0x06, 0x2c, 0x02, 0x15
        ]
    );
}

#[test]
fn compression_round_trip_uses_caller_buffers() {
    let mut input = b"zlib payload".to_vec();
    let original = input.clone();
    let mut compressed = Vec::new();
    let mut output = Vec::new();

    zlib::compress_zlib(&mut input, &mut compressed, 0).unwrap();
    zlib::decompress_zlib(&mut compressed, &mut output).unwrap();

    assert_eq!(input, original);
    assert_eq!(output, original);
}

#[test]
fn decompresses_known_zlib_stream_with_fixed_huffman_payload() {
    let mut compressed = vec![120, 156, 203, 72, 205, 201, 201, 7, 0, 6, 44, 2, 21];
    let mut output = Vec::new();

    zlib::decompress_zlib(&mut compressed, &mut output).unwrap();

    assert_eq!(output, b"hello");
}

#[test]
fn rejects_bad_header_check_bits() {
    let mut compressed = vec![0x78, 0x02, 1, 0, 0, 255, 255, 0, 0, 0, 1];
    let mut output = b"stale".to_vec();

    let error = zlib::decompress_zlib(&mut compressed, &mut output).unwrap_err();

    assert_eq!(error, DecompressionError::InvalidData);
    assert!(output.is_empty());
}

#[test]
fn rejects_preset_dictionary_streams() {
    let mut compressed = vec![0x78, 0x20, 0, 0, 0, 0, 1, 0, 0, 0, 1];
    let mut output = Vec::new();

    let error = zlib::decompress_zlib(&mut compressed, &mut output).unwrap_err();

    assert_eq!(error, DecompressionError::Unsupported);
}

#[test]
fn rejects_adler32_mismatch_after_successful_deflate_decode() {
    let mut compressed = vec![120, 156, 203, 72, 205, 201, 201, 7, 0, 6, 44, 2, 20];
    let mut output = b"stale".to_vec();

    let error = zlib::decompress_zlib(&mut compressed, &mut output).unwrap_err();

    assert_eq!(error, DecompressionError::InvalidData);
    assert_eq!(
        compressed,
        vec![120, 156, 203, 72, 205, 201, 201, 7, 0, 6, 44, 2, 20]
    );
    assert!(output.is_empty());
}
