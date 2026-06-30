use charm_stream_compression::{
    compress_deflate, compress_gzip, compress_zlib, decompress_deflate, decompress_gzip,
    decompress_zlib,
};

struct Fixture {
    plain: &'static [u8],
    deflate: &'static [u8],
    zlib: &'static [u8],
    gzip: &'static [u8],
}

const FIXTURES: &[Fixture] = &[
    Fixture {
        plain: include_bytes!("data/data_4096.txt"),
        deflate: include_bytes!("data/data_4096.txt.deflate"),
        zlib: include_bytes!("data/data_4096.txt.zlib"),
        gzip: include_bytes!("data/data_4096.txt.gz"),
    },
    Fixture {
        plain: include_bytes!("data/data_32768.txt"),
        deflate: include_bytes!("data/data_32768.txt.deflate"),
        zlib: include_bytes!("data/data_32768.txt.zlib"),
        gzip: include_bytes!("data/data_32768.txt.gz"),
    },
    Fixture {
        plain: include_bytes!("data/data_100000.txt"),
        deflate: include_bytes!("data/data_100000.txt.deflate"),
        zlib: include_bytes!("data/data_100000.txt.zlib"),
        gzip: include_bytes!("data/data_100000.txt.gz"),
    },
];

#[test]
fn decodes_python_zlib_raw_deflate_fixtures() {
    for fixture in FIXTURES {
        let mut compressed = fixture.deflate.to_vec();
        let mut output = Vec::new();

        decompress_deflate(&mut compressed, &mut output).unwrap();

        assert_eq!(output, fixture.plain);
    }
}

#[test]
fn decodes_python_zlib_wrapped_fixtures() {
    for fixture in FIXTURES {
        let mut compressed = fixture.zlib.to_vec();
        let mut output = Vec::new();

        decompress_zlib(&mut compressed, &mut output).unwrap();

        assert_eq!(output, fixture.plain);
    }
}

#[test]
fn decodes_python_gzip_fixtures() {
    for fixture in FIXTURES {
        let mut compressed = fixture.gzip.to_vec();
        let mut output = Vec::new();

        decompress_gzip(&mut compressed, &mut output).unwrap();

        assert_eq!(output, fixture.plain);
    }
}

#[test]
fn raw_deflate_compression_matches_python_fixture_bytes() {
    for fixture in FIXTURES {
        let mut compressed = Vec::new();

        compress_deflate(fixture.plain, &mut compressed, 6).unwrap();

        assert_eq!(compressed, fixture.deflate);
    }
}

#[test]
fn zlib_compression_matches_python_fixture_bytes() {
    for fixture in FIXTURES {
        let mut compressed = Vec::new();

        compress_zlib(fixture.plain, &mut compressed, 6).unwrap();

        assert_eq!(compressed, fixture.zlib);
    }
}

#[test]
fn gzip_compression_matches_python_fixture_bytes() {
    for fixture in FIXTURES {
        let mut compressed = Vec::new();

        compress_gzip(fixture.plain, &mut compressed, 6).unwrap();

        assert_eq!(compressed, fixture.gzip);
    }
}
