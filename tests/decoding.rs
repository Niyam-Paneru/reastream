//! Tests for the decoding layer.
//!
//! Windows shell redirection produces UTF-16LE, which is why this layer exists
//! at all. The property worth testing is exactness: a stream must come out the
//! same length and content it went in as, in both encodings, regardless of how
//! the reads happen to be sized.

use std::io::{self, Cursor, Read};

use reastream::decoding::{detect, read_all, DecodingReader, Encoding, BOM_PREFIX};

fn read_all_bytes(input: &[u8], chunk: usize) -> (Vec<u8>, Option<Encoding>) {
    let mut reader = DecodingReader::new(Cursor::new(input.to_vec()));
    let mut out = Vec::new();
    let mut buffer = vec![0u8; chunk];
    loop {
        let read = reader.read(&mut buffer).expect("read failed");
        if read == 0 {
            break;
        }
        out.extend_from_slice(&buffer[..read]);
    }
    (out, reader.encoding())
}

/// Limit the source independently of the decoder's requested buffer size.
struct ShortReads<'a> {
    remaining: &'a [u8],
    limit: usize,
}

impl Read for ShortReads<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let take = buf.len().min(self.limit).min(self.remaining.len());
        buf[..take].copy_from_slice(&self.remaining[..take]);
        self.remaining = &self.remaining[take..];
        Ok(take)
    }
}

fn utf16_bytes(units: &[u16], encoding: Encoding) -> Vec<u8> {
    let mut bytes = match encoding {
        Encoding::Utf16Le => vec![0xff, 0xfe],
        Encoding::Utf16Be => vec![0xfe, 0xff],
        _ => panic!("expected a UTF-16 encoding"),
    };
    for unit in units {
        bytes.extend_from_slice(&match encoding {
            Encoding::Utf16Le => unit.to_le_bytes(),
            _ => unit.to_be_bytes(),
        });
    }
    bytes
}

fn assert_decoded_across_reads(input: &[u8], expected: &[u8], encoding: Encoding) {
    for source_limit in [1, 2, 3, 7] {
        for output_limit in [1, 2, 3, 8, 64] {
            let source = ShortReads {
                remaining: input,
                limit: source_limit,
            };
            let mut reader = DecodingReader::new(source);
            let mut output = Vec::new();
            let mut buffer = vec![0; output_limit];
            loop {
                let count = reader.read(&mut buffer).expect("decode failed");
                if count == 0 {
                    break;
                }
                output.extend_from_slice(&buffer[..count]);
            }
            assert_eq!(
                output, expected,
                "{encoding:?}, source limit {source_limit}, output limit {output_limit}"
            );
            assert_eq!(reader.encoding(), Some(encoding));
            assert_eq!(reader.bytes_in(), input.len());
            assert_eq!(reader.bytes_out(), expected.len());
            // EOF finalization must not emit a pending replacement twice.
            assert_eq!(reader.read(&mut buffer).unwrap(), 0);
            assert_eq!(reader.bytes_out(), expected.len());
        }
    }
}

#[test]
fn utf8_passes_through_unchanged() {
    let input = br#"{"a":"b","c":[1,2,3]}"#;
    for chunk in [1usize, 2, 3, 7, BOM_PREFIX, 4096] {
        let (out, encoding) = read_all_bytes(input, chunk);
        assert_eq!(out, input, "chunk {chunk} changed the bytes");
        assert_eq!(encoding, Some(Encoding::Utf8));
    }
}

#[test]
fn a_utf8_bom_is_stripped() {
    let mut input = vec![0xef, 0xbb, 0xbf];
    input.extend_from_slice(br#"{"a":1}"#);
    let (out, encoding) = read_all_bytes(&input, 4096);
    assert_eq!(out, br#"{"a":1}"#);
    assert_eq!(encoding, Some(Encoding::Utf8WithBom));
}

#[test]
fn utf16le_is_transcoded_to_utf8() {
    // This is the shape a captured REA document actually arrives in.
    let text = r#"{"a":"b"}"#;
    let mut input = vec![0xff, 0xfe];
    for unit in text.encode_utf16() {
        input.extend_from_slice(&unit.to_le_bytes());
    }
    for chunk in [2usize, 3, 5, 8, 64, 4096] {
        let (out, encoding) = read_all_bytes(&input, chunk);
        assert_eq!(
            out,
            text.as_bytes(),
            "chunk {chunk} changed the transcoding"
        );
        assert_eq!(encoding, Some(Encoding::Utf16Le));
    }
}

#[test]
fn utf16be_is_transcoded_to_utf8() {
    let text = r#"{"a":"b"}"#;
    let mut input = vec![0xfe, 0xff];
    for unit in text.encode_utf16() {
        input.extend_from_slice(&unit.to_be_bytes());
    }
    let (out, encoding) = read_all_bytes(&input, 4096);
    assert_eq!(out, text.as_bytes());
    assert_eq!(encoding, Some(Encoding::Utf16Be));
}

#[test]
fn non_ascii_survives_transcoding() {
    // The byte count is what the caller reports as "bytes kept", so a character
    // that survives as the wrong length would misreport the whole projection.
    let text = r#"{"name":"café — ☃"}"#;
    let mut input = vec![0xff, 0xfe];
    for unit in text.encode_utf16() {
        input.extend_from_slice(&unit.to_le_bytes());
    }
    let (out, _) = read_all_bytes(&input, 4);
    assert_eq!(out, text.as_bytes());
}

#[test]
fn detect_reports_what_the_declared_bom_says() {
    assert_eq!(detect(b"\xff\xfe"), Encoding::Utf16Le);
    assert_eq!(detect(b"\xfe\xff"), Encoding::Utf16Be);
    assert_eq!(detect(b"\xef\xbb\xbf"), Encoding::Utf8WithBom);
    // Two bytes cannot declare a BOM, so UTF-8 is the only honest answer.
    assert_eq!(detect(b"{"), Encoding::Utf8);
    assert_eq!(detect(&[]), Encoding::Utf8);
}

#[test]
fn read_all_reports_length_and_encoding() {
    let text = r#"{"a":1}"#;
    let mut input = vec![0xff, 0xfe];
    for unit in text.encode_utf16() {
        input.extend_from_slice(&unit.to_le_bytes());
    }
    let (out, encoding) = read_all(Cursor::new(input)).expect("read_all");
    assert_eq!(out, text.as_bytes());
    assert_eq!(encoding, Encoding::Utf16Le);
}

#[test]
fn a_reader_that_delivers_one_byte_at_a_time_still_decodes() {
    // Byte-at-a-time is the hardest case for the code-unit split.
    let text = r#"{"a":"b"}"#;
    let mut input = vec![0xff, 0xfe];
    for unit in text.encode_utf16() {
        input.extend_from_slice(&unit.to_le_bytes());
    }
    let source = ShortReads {
        remaining: &input,
        limit: 1,
    };
    let (out, _) = read_all(source).expect("decode failed");
    assert_eq!(out, text.as_bytes());
}

#[test]
fn unpaired_surrogates_become_replacement_characters() {
    // A lone surrogate half is not valid UTF-8; dropping it silently would move
    // every later byte, so it is replaced instead.
    let input = [0xff, 0xfe, 0x00, 0xd8, 0x41, 0x00];
    let (out, encoding) = read_all_bytes(&input, 4);
    assert_eq!(encoding, Some(Encoding::Utf16Le));
    assert_eq!(out, "\u{fffd}A".as_bytes());
}

#[test]
fn supplementary_characters_survive_short_reads_in_both_byte_orders() {
    for encoding in [Encoding::Utf16Le, Encoding::Utf16Be] {
        for text in ["\u{10000}😀\u{10ffff}", "A😀Z", "😀", "A\u{feff}😀Z"] {
            let input = utf16_bytes(&text.encode_utf16().collect::<Vec<_>>(), encoding);
            assert_decoded_across_reads(&input, text.as_bytes(), encoding);
        }
    }
}

#[test]
fn malformed_surrogates_match_standard_lossy_decoding_across_reads() {
    let cases: &[&[u16]] = &[
        &[0xd800],
        &[0xdc00],
        &[0xd800, 0x0041],
        &[0xd800, 0xd801, 0xdc01],
        &[0xd800, 0xd800],
        &[0xdc00, 0xd800, 0xdc00],
    ];
    for encoding in [Encoding::Utf16Le, Encoding::Utf16Be] {
        for units in cases {
            let input = utf16_bytes(units, encoding);
            let expected = String::from_utf16_lossy(units);
            assert_decoded_across_reads(&input, expected.as_bytes(), encoding);
        }
    }
}

#[test]
fn eof_decides_short_prefixes_and_strips_complete_boms() {
    let cases: &[(&[u8], &[u8], Encoding)] = &[
        (b"", b"", Encoding::Utf8),
        (b"a", b"a", Encoding::Utf8),
        (b"ab", b"ab", Encoding::Utf8),
        (b"abc", b"abc", Encoding::Utf8),
        (b"\xef\xbb\xbf", b"", Encoding::Utf8WithBom),
        (b"\xff\xfe", b"", Encoding::Utf16Le),
        (b"\xfe\xff", b"", Encoding::Utf16Be),
        // A partial UTF-8 BOM does not declare an encoding; preserve its bytes.
        (b"\xef", b"\xef", Encoding::Utf8),
        (b"\xef\xbb", b"\xef\xbb", Encoding::Utf8),
    ];
    for (input, expected, encoding) in cases {
        assert_decoded_across_reads(input, expected, *encoding);
    }
}

#[test]
fn utf8_bom_and_unicode_survive_short_reads() {
    let mut input = vec![0xef, 0xbb, 0xbf];
    input.extend_from_slice("A😀Z".as_bytes());
    assert_decoded_across_reads(&input, "A😀Z".as_bytes(), Encoding::Utf8WithBom);
}

#[test]
fn an_odd_utf16_byte_at_eof_is_replaced_instead_of_discarded() {
    for encoding in [Encoding::Utf16Le, Encoding::Utf16Be] {
        for units in [&[][..], &[0x0041][..], &[0xd800][..]] {
            let mut input = utf16_bytes(units, encoding);
            input.push(0x41);
            let expected = format!("{}\u{fffd}", String::from_utf16_lossy(units));
            assert_decoded_across_reads(&input, expected.as_bytes(), encoding);
        }
    }
}

#[test]
fn an_empty_destination_does_not_read_or_change_state() {
    struct MustNotRead;
    impl Read for MustNotRead {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            panic!("an empty destination must not read the source");
        }
    }
    let mut reader = DecodingReader::new(MustNotRead);
    assert_eq!(reader.read(&mut []).unwrap(), 0);
    assert_eq!(reader.encoding(), None);
    assert_eq!(reader.bytes_in(), 0);
    assert_eq!(reader.bytes_out(), 0);
}

#[test]
fn utf16_short_reads_preserve_unicode_in_projected_records() {
    let example = include_str!("../examples/small-result.json");
    for encoding in [Encoding::Utf16Le, Encoding::Utf16Be] {
        let input = utf16_bytes(&example.encode_utf16().collect::<Vec<_>>(), encoding);
        let source = ShortReads {
            remaining: &input,
            limit: 1,
        };
        let dossier = reastream::Dossier::open(source).expect("project example");
        assert!(dossier.complete);
        assert_eq!(dossier.encoding, Some(encoding));
        assert_eq!(dossier.records.len(), 2);
        assert!(dossier.records[1]
            .fields
            .contains(&("label".to_string(), "Launch 🚀".to_string())));
        assert!(!dossier.records[1]
            .fields
            .iter()
            .any(|(name, _)| name == "details"));
    }
}
