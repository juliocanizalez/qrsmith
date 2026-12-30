mod common;

use common::*;

fn assert_fails(output: std::process::Output, code: i32, message: &str) {
    let errors = stderr(&output);
    assert_eq!(output.status.code(), Some(code), "{errors}");
    assert!(errors.contains(message), "{errors}");
    assert!(output.stdout.is_empty());
}

fn payload(output: std::process::Output) -> String {
    assert!(output.status.success(), "{}", stderr(&output));
    String::from_utf8(decode_terminal(&stdout(&output), Theme::Dark).bytes).unwrap()
}

#[test]
fn rejects_an_empty_argument() {
    assert_fails(run(&[""]), 2, "input is empty");
}

#[test]
fn rejects_empty_stdin() {
    assert_fails(run_with_stdin(&["-"], b"\n"), 2, "input is empty");
}

#[test]
fn rejects_data_that_does_not_fit() {
    let text = "a".repeat(2954);
    assert_fails(
        run(&["--ecc", "L", &text]),
        1,
        "level L; shorten the input\n",
    );
    assert_fails(run(&[&text]), 1, "shorten the input or use --ecc L");
}

#[test]
fn rejects_non_ascii_data_that_does_not_fit() {
    let text = "é".repeat(1500);
    assert_fails(run(&["--ecc", "L", &text]), 1, "data too long");
}

#[test]
fn rejects_endless_stdin_without_reading_it_all() {
    let output = run_with_stdin(&["-"], &[b'a'; 9000]);
    assert_fails(output, 1, "data too long");
}

#[test]
fn rejects_an_unknown_error_correction_level() {
    assert_fails(run(&["--ecc", "X", "hi"]), 2, "invalid value");
}

#[test]
fn rejects_an_unknown_file_extension() {
    assert_fails(run(&["hi", "-o", "code.jpg"]), 2, ".svg or .png");
}

#[test]
fn rejects_file_options_without_an_output_file() {
    for option in [["--scale", "4"], ["--fg", "#000000"], ["--bg", "#ffffff"]] {
        assert_fails(run(&[option[0], option[1], "hi"]), 2, "add --output");
    }
}

#[test]
fn rejects_text_together_with_a_subcommand() {
    let output = run(&["hello", "vcard", "--first-name", "Ada"]);
    assert_fails(output, 2, "not both");
}

#[test]
fn never_overwrites_a_file_without_force() {
    let path = temp_dir("overwrite").join("code.svg");
    std::fs::write(&path, "keep me").unwrap();
    let path_text = path.to_str().unwrap();

    assert_fails(run(&["hi", "-o", path_text]), 1, "already exists");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep me");

    assert!(run(&["hi", "-o", path_text, "-f"]).status.success());
    assert!(std::fs::read_to_string(&path).unwrap().starts_with("<svg"));
}

#[test]
fn reports_an_unwritable_path() {
    let path = temp_dir("unwritable").join("missing").join("code.png");
    assert_fails(
        run(&["hi", "-o", path.to_str().unwrap()]),
        1,
        "cannot write",
    );
}

#[test]
fn sizes_files_from_scale_and_quiet_zone() {
    let path = temp_dir("size").join("code.png");
    let path_text = path.to_str().unwrap();
    assert!(run(&["hi", "-o", path_text]).status.success());
    assert_eq!(read_png(&path).0, (21 + 2 * 4) * 8);

    let args = [
        "hi",
        "-f",
        "-o",
        path_text,
        "--scale",
        "3",
        "--quiet-zone",
        "1",
    ];
    assert!(run(&args).status.success());
    assert_eq!(read_png(&path).0, (21 + 2) * 3);
}

#[test]
fn rejects_a_scale_or_quiet_zone_out_of_range() {
    for option in [["--scale", "0"], ["--scale", "65"], ["--quiet-zone", "33"]] {
        assert_fails(run(&[option[0], option[1], "hi"]), 2, "is not in");
    }
}

#[test]
fn paints_files_with_custom_colors() {
    let dir = temp_dir("colors");
    let png = dir.join("code.png");
    let svg = dir.join("code.svg");
    for path in [&png, &svg] {
        let output = run(&[
            "hi",
            "--fg",
            "#036",
            "--bg",
            "FFEECC",
            "-o",
            path.to_str().unwrap(),
        ]);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
    }
    let (size, pixels) = read_png(&png);
    assert_eq!(pixels[0], [0xff, 0xee, 0xcc]);
    assert_eq!(pixels[4 * 8 * size + 4 * 8], [0x00, 0x33, 0x66]);
    let source = std::fs::read_to_string(&svg).unwrap();
    assert!(source.contains("fill=\"#ffeecc\"") && source.contains("fill=\"#003366\""));
}

#[test]
fn swaps_file_colors_when_inverted() {
    let path = temp_dir("invert").join("code.png");
    let output = run(&["hi", "--invert", "-o", path.to_str().unwrap()]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(read_png(&path).1[0], [0, 0, 0]);
}

#[test]
fn rejects_an_invalid_color() {
    for color in ["red", "#12", "#gggggg", "+12345", "#ééé"] {
        assert_fails(run(&["hi", "--fg", color, "-o", "x.png"]), 2, "not a color");
    }
}

#[test]
fn warns_about_low_contrast_but_still_writes() {
    let path = temp_dir("contrast").join("code.png");
    let output = run(&[
        "hi",
        "--fg",
        "#777777",
        "--bg",
        "#888888",
        "-o",
        path.to_str().unwrap(),
    ]);
    assert!(output.status.success());
    assert!(stderr(&output).contains("low contrast"));
    assert!(path.exists());
}

#[test]
fn warns_about_light_on_dark_colors() {
    let path = temp_dir("polarity").join("code.png");
    let output = run(&[
        "hi",
        "--fg",
        "#fff",
        "--bg",
        "#000",
        "-o",
        path.to_str().unwrap(),
    ]);
    assert!(stderr(&output).contains("light on dark"));
}

#[test]
fn judges_polarity_from_the_painted_colors() {
    let path = temp_dir("painted").join("code.svg");
    let path = path.to_str().unwrap();
    let swapped = run(&["hi", "--fg", "#fff", "--bg", "#000", "--invert", "-o", path]);
    assert!(swapped.status.success());
    assert_eq!(stderr(&swapped), "");

    let inverted = run(&["hi", "--fg", "#036", "--invert", "-f", "-o", path]);
    assert!(stderr(&inverted).contains("#ffffff on #003366 is light on dark"));
}

#[test]
fn builds_a_wifi_payload_with_escaped_values() {
    let args = [
        "wifi",
        "--ssid",
        r#"Café "Up;stairs""#,
        "--password",
        r"a\b;c,d:e",
    ];
    assert_eq!(
        payload(run(&args)),
        r#"WIFI:T:WPA;S:Café \"Up\;stairs\";P:a\\b\;c\,d\:e;;"#
    );
}

#[test]
fn accepts_a_wifi_password_that_starts_with_a_hyphen() {
    let args = ["wifi", "--ssid", "Lobby", "--password", "-dash-first"];
    assert_eq!(payload(run(&args)), "WIFI:T:WPA;S:Lobby;P:-dash-first;;");
}

#[test]
fn marks_hidden_and_open_wifi_networks() {
    let args = [
        "wifi",
        "--ssid",
        "Lobby",
        "--security",
        "nopass",
        "--hidden",
    ];
    assert_eq!(payload(run(&args)), "WIFI:T:nopass;S:Lobby;H:true;;");
}

#[test]
fn reads_the_wifi_password_from_the_environment() {
    let output = command(&["wifi", "--ssid", "Lobby", "--security", "wep"])
        .env("QRSMITH_WIFI_PASSWORD", "from-env")
        .output()
        .unwrap();
    assert_eq!(payload(output), "WIFI:T:WEP;S:Lobby;P:from-env;;");
}

#[test]
fn reads_the_wifi_password_from_stdin_over_the_environment() {
    let mut child = command(&["wifi", "--ssid", "Lobby", "--password-stdin"])
        .env("QRSMITH_WIFI_PASSWORD", "from-env")
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"from-stdin\n").unwrap();
    assert_eq!(
        payload(child.wait_with_output().unwrap()),
        "WIFI:T:WPA;S:Lobby;P:from-stdin;;"
    );
}

#[test]
fn ignores_the_password_variable_for_open_networks() {
    let output = command(&["wifi", "--ssid", "Lobby", "--security", "nopass"])
        .env("QRSMITH_WIFI_PASSWORD", "unrelated")
        .output()
        .unwrap();
    assert_eq!(payload(output), "WIFI:T:nopass;S:Lobby;;");
}

#[test]
fn never_prints_the_password_variable_in_help() {
    let output = command(&["wifi", "--help"])
        .env("QRSMITH_WIFI_PASSWORD", "top-secret-value")
        .output()
        .unwrap();
    assert!(!stdout(&output).contains("top-secret-value"));
}

#[test]
fn rejects_both_password_flags() {
    let args = ["wifi", "--ssid", "a", "--password", "b", "--password-stdin"];
    assert_fails(run(&args), 2, "cannot be used with");
}

#[test]
fn rejects_a_secured_network_without_a_password() {
    assert_fails(run(&["wifi", "--ssid", "a"]), 2, "password is required");
}

#[test]
fn rejects_a_password_for_an_open_network() {
    let args = [
        "wifi",
        "--ssid",
        "a",
        "--security",
        "nopass",
        "--password",
        "b",
    ];
    assert_fails(run(&args), 2, "takes no password");
}

#[test]
fn rejects_bad_wifi_values_without_echoing_the_password() {
    let long = "s".repeat(33);
    assert_fails(
        run(&["wifi", "--ssid", "", "--password", "b"]),
        2,
        "network name is empty",
    );
    assert_fails(
        run(&["wifi", "--ssid", &long, "--password", "b"]),
        2,
        "longer than 32 bytes",
    );
    assert_fails(
        run_with_stdin(&["wifi", "--ssid", "a", "--password-stdin"], b""),
        2,
        "password is empty",
    );
    let output = run(&["wifi", "--ssid", "a", "--password", "hunter2\tx"]);
    assert!(!stderr(&output).contains("hunter2"));
    assert_fails(output, 2, "control characters");
}

#[test]
fn builds_a_vcard_with_escaped_values() {
    let args = [
        "vcard",
        "--first-name",
        "Ada",
        "--last-name",
        "Example",
        "--org",
        "Widgets, Inc; R\\D",
        "--title",
        "Engineer",
        "--phone",
        "+1 555 0100",
        "--email",
        "ada@example.com",
        "--url",
        "https://example.com/a,b;c",
    ];
    assert_eq!(
        payload(run(&args)),
        [
            "BEGIN:VCARD",
            "VERSION:3.0",
            "N:Example;Ada;;;",
            "FN:Ada Example",
            "ORG:Widgets\\, Inc\\; R\\\\D",
            "TITLE:Engineer",
            "TEL:+1 555 0100",
            "EMAIL:ada@example.com",
            "URL:https://example.com/a,b;c",
            "END:VCARD",
        ]
        .join("\r\n")
    );
}

#[test]
fn builds_a_vcard_from_a_single_name() {
    let text = payload(run(&["vcard", "--last-name", "Example"]));
    assert!(text.contains("N:Example;;;;\r\nFN:Example\r\n"));
}

#[test]
fn rejects_a_vcard_without_a_name() {
    assert_fails(run(&["vcard"]), 2, "--first-name");
    assert_fails(run(&["vcard", "--first-name", " "]), 2, "name is empty");
}

#[test]
fn rejects_line_breaks_in_vcard_fields() {
    let args = ["vcard", "--first-name", "Ada", "--url", "a\r\nTEL:1"];
    assert_fails(run(&args), 2, "control characters");
}

#[test]
fn prints_completions_for_every_shell() {
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        let output = run(&["completions", shell]);
        assert!(output.status.success(), "{shell}");
        assert!(stdout(&output).contains("qrsmith"), "{shell}");
    }
}

#[test]
fn exits_cleanly_when_the_reader_closes_the_pipe() {
    let mut child = command(&["completions", "bash"]).spawn().unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
}

#[test]
fn prints_the_package_version() {
    assert_eq!(
        stdout(&run(&["--version"])).trim(),
        format!("qrsmith {}", env!("CARGO_PKG_VERSION"))
    );
}
