mod common;

use common::*;

const URL: &str = "https://example.com/menu?table=12";
const BYTE_MODE: u8 = 0b0100;

fn png_of(args: &[&str], name: &str) -> Decoded {
    let path = temp_dir(name).join("code.png");
    let mut args = args.to_vec();
    args.extend(["-o", path.to_str().unwrap()]);
    let output = run(&args);
    assert!(output.status.success(), "{}", stderr(&output));
    decode_png(&path)
}

#[test]
fn round_trips_text_through_a_dark_terminal() {
    let output = run(&[URL]);
    assert!(output.status.success());
    assert_eq!(
        decode_terminal(&stdout(&output), Theme::Dark).bytes,
        URL.as_bytes()
    );
}

#[test]
fn round_trips_text_through_a_light_terminal_when_inverted() {
    let output = run(&["--invert", URL]);
    assert_eq!(
        decode_terminal(&stdout(&output), Theme::Light).bytes,
        URL.as_bytes()
    );
}

#[test]
fn emits_no_escape_codes_when_piped() {
    assert!(!stdout(&run(&[URL])).contains('\x1b'));
}

#[test]
fn draws_two_rows_of_modules_per_line() {
    let text = stdout(&run(&["--quiet-zone", "0", "hi"]));
    assert_eq!(text.lines().count(), 11);
    assert!(text.lines().all(|line| line.chars().count() == 21));
}

#[test]
fn round_trips_text_through_png() {
    assert_eq!(png_of(&[URL], "png").bytes, URL.as_bytes());
}

#[test]
fn round_trips_text_through_svg() {
    let path = temp_dir("svg").join("code.SVG");
    assert!(run(&[URL, "-o", path.to_str().unwrap()]).status.success());
    assert_eq!(decode_svg(&path).bytes, URL.as_bytes());
}

#[test]
fn round_trips_unicode_text() {
    let text = "Crème brûlée, 東京, こんにちは, Ω ≈ ç, 🎉";
    assert_eq!(png_of(&[text], "unicode").bytes, text.as_bytes());
}

#[test]
fn encodes_non_ascii_text_as_a_byte_segment() {
    let decoded = png_of(&["ああああああああ"], "byte-mode");
    assert_eq!(decoded.mode, BYTE_MODE);
    assert_eq!(decoded.bytes, "ああああああああ".as_bytes());
}

#[test]
fn applies_the_requested_error_correction_level() {
    for (name, format_bits) in [("L", 1), ("M", 0), ("Q", 3), ("H", 2)] {
        let decoded = png_of(&["--ecc", name, URL], &format!("ecc-{name}"));
        assert_eq!(decoded.ecc_level, format_bits, "level {name}");
    }
    assert_eq!(png_of(&["--ecc", "h", URL], "ecc-lowercase").ecc_level, 2);
}

#[test]
fn reads_stdin_for_a_dash_and_drops_one_trailing_newline() {
    let output = run_with_stdin(&["-"], b"line one\nline two\r\n");
    assert_eq!(
        decode_terminal(&stdout(&output), Theme::Dark).bytes,
        b"line one\nline two"
    );
}

#[test]
fn reads_piped_stdin_without_an_argument() {
    let output = run_with_stdin(&[], b"piped\n\n");
    assert_eq!(
        decode_terminal(&stdout(&output), Theme::Dark).bytes,
        b"piped\n"
    );
}

#[test]
fn round_trips_binary_stdin() {
    let data: Vec<u8> = (0..=255).collect();
    let output = run_with_stdin(&["-"], &data);
    assert_eq!(decode_terminal(&stdout(&output), Theme::Dark).bytes, data);
}

#[test]
fn encodes_the_largest_payload_a_qr_code_holds() {
    let text = "a".repeat(2953);
    assert_eq!(
        png_of(&["--ecc", "L", &text], "largest").bytes,
        text.as_bytes()
    );
}

#[test]
fn encodes_more_digits_than_bytes() {
    let digits = "7".repeat(7089);
    assert_eq!(
        png_of(&["--ecc", "L", &digits], "digits").bytes,
        digits.as_bytes()
    );
}

#[test]
fn encodes_a_literal_subcommand_name_after_a_double_dash() {
    let output = run(&["--", "wifi"]);
    assert_eq!(
        decode_terminal(&stdout(&output), Theme::Dark).bytes,
        b"wifi"
    );
}
