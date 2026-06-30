use charm_stream_compression::{DecompressionError, gzip};

#[test]
fn compress_writes_valid_gzip_header_stored_deflate_crc32_and_size() {
    let mut input = b"hello".to_vec();
    let mut compressed = Vec::new();

    gzip::compress_gzip(&mut input, &mut compressed, 0).unwrap();

    assert_eq!(input, b"hello");
    assert_eq!(
        compressed,
        vec![
            0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 4, 255, 1, 5, 0, 250, 255, b'h', b'e', b'l', b'l', b'o',
            0x86, 0xa6, 0x10, 0x36, 5, 0, 0, 0,
        ]
    );
}

#[test]
fn compression_round_trip_uses_caller_buffers() {
    let mut input = b"gzip payload".to_vec();
    let original = input.clone();
    let mut compressed = Vec::new();
    let mut output = Vec::new();

    gzip::compress_gzip(&mut input, &mut compressed, 0).unwrap();
    gzip::decompress_gzip(&mut compressed, &mut output).unwrap();

    assert_eq!(input, original);
    assert_eq!(output, original);
}

#[test]
fn decompresses_known_gzip_stream_with_fixed_huffman_payload() {
    let mut compressed = vec![
        31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 203, 72, 205, 201, 201, 7, 0, 134, 166, 16, 54, 5, 0, 0,
        0,
    ];
    let mut output = Vec::new();

    gzip::decompress_gzip(&mut compressed, &mut output).unwrap();

    assert_eq!(output, b"hello");
}

#[test]
fn decompresses_header_with_original_name_and_comment() {
    let mut compressed = vec![
        0x1f, 0x8b, 8, 0x18, 0, 0, 0, 0, 0, 255, b'n', b'a', b'm', b'e', 0, b'c', b'm', b't', 0, 1,
        5, 0, 250, 255, b'h', b'e', b'l', b'l', b'o', 0x86, 0xa6, 0x10, 0x36, 5, 0, 0, 0,
    ];
    let mut output = Vec::new();

    gzip::decompress_gzip(&mut compressed, &mut output).unwrap();

    assert_eq!(output, b"hello");
}

#[test]
fn rejects_invalid_compression_method() {
    let mut compressed = vec![
        0x1f, 0x8b, 0, 0, 0, 0, 0, 0, 0, 255, 1, 0, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    let mut output = b"stale".to_vec();

    let error = gzip::decompress_gzip(&mut compressed, &mut output).unwrap_err();

    assert_eq!(error, DecompressionError::InvalidData);
    assert!(output.is_empty());
}

#[test]
fn rejects_crc32_mismatch_after_successful_deflate_decode() {
    let mut compressed = vec![
        31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 203, 72, 205, 201, 201, 7, 0, 134, 166, 16, 55, 5, 0, 0,
        0,
    ];
    let mut output = b"stale".to_vec();

    let error = gzip::decompress_gzip(&mut compressed, &mut output).unwrap_err();

    assert_eq!(error, DecompressionError::InvalidData);
    assert!(output.is_empty());
}

#[test]
fn rejects_size_mismatch_after_successful_deflate_decode() {
    let mut compressed = vec![
        31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 203, 72, 205, 201, 201, 7, 0, 134, 166, 16, 54, 4, 0, 0,
        0,
    ];
    let mut output = Vec::new();

    let error = gzip::decompress_gzip(&mut compressed, &mut output).unwrap_err();

    assert_eq!(error, DecompressionError::InvalidData);
    assert!(output.is_empty());
}
