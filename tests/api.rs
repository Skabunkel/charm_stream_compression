use charm_stream_compression::{
    CompressionError, DecompressionError, compress_deflate, compress_gzip, compress_zlib,
    decompress_deflate, decompress_gzip, decompress_zlib,
};

#[test]
fn top_level_deflate_wrappers_round_trip_without_touching_input() {
    let mut input = b"top level deflate".to_vec();
    let original = input.clone();
    let mut compressed = Vec::new();
    let mut output = Vec::new();

    compress_deflate(&mut input, &mut compressed, 6).unwrap();
    decompress_deflate(&mut compressed, &mut output).unwrap();

    assert_eq!(input, original);
    assert_eq!(output, original);
}

#[test]
fn top_level_zlib_wrappers_round_trip_without_touching_input() {
    let mut input = vec![0, 1, 2, 3, 4, 5, 250, 251, 252, 253, 254, 255];
    let original = input.clone();
    let mut compressed = Vec::new();
    let mut output = Vec::new();

    compress_zlib(&mut input, &mut compressed, 6).unwrap();
    decompress_zlib(&mut compressed, &mut output).unwrap();

    assert_eq!(input, original);
    assert_eq!(output, original);
}

#[test]
fn top_level_gzip_wrappers_round_trip_without_touching_input() {
    let mut input = b"top level gzip".to_vec();
    let original = input.clone();
    let mut compressed = Vec::new();
    let mut output = Vec::new();

    compress_gzip(&mut input, &mut compressed, 6).unwrap();
    decompress_gzip(&mut compressed, &mut output).unwrap();

    assert_eq!(input, original);
    assert_eq!(output, original);
}

#[test]
fn errors_are_shared_and_not_algorithm_specific() {
    assert_eq!(
        CompressionError::OutputTooLarge.to_string(),
        "compressed output is too large"
    );
    assert_eq!(
        DecompressionError::UnexpectedEof.to_string(),
        "unexpected end of compressed input"
    );
}
