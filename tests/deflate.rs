use charm_stream_compression::deflate;

#[test]
fn compress_empty_as_single_final_stored_block() {
    let mut input = Vec::new();
    let mut compressed = vec![0xaa];

    deflate::compress_deflate(&mut input, &mut compressed, 0).unwrap();

    assert!(input.is_empty());
    assert_eq!(compressed, vec![1, 0, 0, 255, 255]);
}

#[test]
fn compress_hello_as_stored_block_and_decompress_it() {
    let mut input = b"hello".to_vec();
    let mut compressed = Vec::new();

    deflate::compress_deflate(&mut input, &mut compressed, 0).unwrap();

    assert_eq!(input, b"hello");
    assert_eq!(
        compressed,
        vec![1, 5, 0, 250, 255, b'h', b'e', b'l', b'l', b'o']
    );

    let mut output = Vec::new();
    deflate::decompress_deflate(&mut compressed, &mut output).unwrap();
    assert_eq!(output, b"hello");
}

#[test]
fn compress_splits_stored_blocks_at_u16_limit() {
    let mut input = vec![b'a'; 65_536];
    let mut compressed = Vec::new();

    deflate::compress_deflate(&mut input, &mut compressed, 0).unwrap();

    assert_eq!(&compressed[..5], &[0, 255, 255, 0, 0]);
    assert_eq!(compressed[65_540], 1);
    assert_eq!(&compressed[65_541..65_545], &[1, 0, 254, 255]);

    let mut output = Vec::new();
    deflate::decompress_deflate(&mut compressed, &mut output).unwrap();
    assert_eq!(output, input);
}

#[test]
fn decompresses_fixed_huffman_stream_from_zlib_encoder() {
    let mut compressed = vec![203, 72, 205, 201, 201, 7, 0];
    let mut output = Vec::new();

    deflate::decompress_deflate(&mut compressed, &mut output).unwrap();

    assert_eq!(compressed, vec![203, 72, 205, 201, 201, 7, 0]);
    assert_eq!(output, b"hello");
}

#[test]
fn decompresses_dynamic_huffman_stream_from_zlib_encoder() {
    let mut compressed = vec![
        237, 213, 81, 9, 0, 32, 12, 69, 209, 76, 106, 162, 169, 33, 54, 211, 27, 67, 132, 243, 177,
        23, 224, 114, 96, 49, 215, 14, 167, 1, 3, 12, 48, 192, 0, 3, 12, 48, 192, 0, 3, 12, 48,
        192, 0, 3, 79, 13, 100, 157, 214, 135, 85, 64, 1, 5, 20, 80, 64, 129, 252, 246, 39, 94,
    ];
    let expected = [b"abcd".repeat(1000), b"xyz123".repeat(333)].concat();
    let mut output = Vec::new();

    deflate::decompress_deflate(&mut compressed, &mut output).unwrap();

    assert_eq!(output, expected);
}

#[test]
fn rejects_bad_stored_block_ones_complement() {
    let mut compressed = vec![1, 5, 0, 5, 0, b'h', b'e', b'l', b'l', b'o'];
    let mut output = b"stale".to_vec();

    let error = deflate::decompress_deflate(&mut compressed, &mut output).unwrap_err();

    assert_eq!(
        error,
        charm_stream_compression::DecompressionError::InvalidData
    );
    assert_eq!(
        compressed,
        vec![1, 5, 0, 5, 0, b'h', b'e', b'l', b'l', b'o']
    );
    assert!(output.is_empty());
}
