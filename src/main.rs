mod cli;
mod payload;
mod qr;
mod render;

use std::ffi::OsStr;
use std::fs::OpenOptions;
use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::{CommandFactory, Parser};
use qrcode::EcLevel;
use qrcode::types::QrError;

use cli::{Cli, Command, Ecc, Options, Security, Wifi};
use render::Rgb;

const MAX_STDIN_BYTES: u64 = 8 * 1024;
const MIN_CONTRAST: f64 = 3.0;

enum Failure {
    Usage(String),
    Runtime(String),
}

#[derive(Clone, Copy)]
enum Format {
    Svg,
    Png,
}

fn main() -> ExitCode {
    let (message, code) = match run(Cli::parse()) {
        Ok(()) => return ExitCode::SUCCESS,
        Err(Failure::Usage(message)) => (message, 2),
        Err(Failure::Runtime(message)) => (message, 1),
    };
    eprintln!("error: {message}");
    ExitCode::from(code)
}

fn run(cli: Cli) -> Result<(), Failure> {
    let Cli {
        command,
        text,
        options,
    } = cli;
    if command.is_some() && text.is_some() {
        return Err(Failure::Usage(
            "pass either text or a subcommand, not both".into(),
        ));
    }
    if let Some(Command::Completions { shell }) = command {
        let mut script = Vec::new();
        clap_complete::generate(shell, &mut Cli::command(), "qrsmith", &mut script);
        return print(&script);
    }

    let format = options.output.as_deref().map(format_of).transpose()?;
    if format.is_none() && (options.scale.is_some() || options.fg.is_some() || options.bg.is_some())
    {
        return Err(Failure::Usage(
            "--scale, --fg and --bg only apply to files; add --output".into(),
        ));
    }

    let data = match command {
        Some(Command::Wifi(wifi)) => payload::wifi(&wifi, wifi_password(&wifi)?.as_deref())
            .map_err(Failure::Usage)?
            .into_bytes(),
        Some(Command::Vcard(vcard)) => payload::vcard(&vcard).map_err(Failure::Usage)?.into_bytes(),
        _ => match text {
            Some(text) if text != "-" => text.into_bytes(),
            None if io::stdin().is_terminal() => {
                return Err(Failure::Usage(
                    "nothing to encode: pass text, pipe it in, or see 'qrsmith --help'".into(),
                ));
            }
            _ => trim_newline(read_stdin()?),
        },
    };
    if data.is_empty() {
        return Err(Failure::Usage(
            "nothing to encode: the input is empty".into(),
        ));
    }

    emit(&data, &options, format)
}

fn emit(data: &[u8], options: &Options, format: Option<Format>) -> Result<(), Failure> {
    let level = match options.ecc {
        Ecc::Low => EcLevel::L,
        Ecc::Medium => EcLevel::M,
        Ecc::Quartile => EcLevel::Q,
        Ecc::High => EcLevel::H,
    };
    let symbol = qr::Symbol::encode(data, level, options.quiet_zone as usize).map_err(|error| {
        Failure::Runtime(match error {
            QrError::DataTooLong => {
                let remedy = if level == EcLevel::L {
                    "shorten the input"
                } else {
                    "shorten the input or use --ecc L"
                };
                format!("data too long for a QR code at error correction level {level:?}; {remedy}")
            }
            other => format!("cannot encode the input: {other}"),
        })
    })?;

    let (Some(path), Some(format)) = (options.output.as_deref(), format) else {
        let ansi = io::stdout().is_terminal()
            && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty());
        return print(render::terminal(&symbol, options.invert, ansi).as_bytes());
    };

    let mut fg = options.fg.unwrap_or(Rgb::BLACK);
    let mut bg = options.bg.unwrap_or(Rgb::WHITE);
    if options.invert {
        std::mem::swap(&mut fg, &mut bg);
    }
    if options.fg.is_some() || options.bg.is_some() {
        warn_about_colors(fg, bg);
    }
    let scale = options.scale.unwrap_or(8) as usize;
    let bytes = match format {
        Format::Svg => render::svg(&symbol, scale, fg, bg).into_bytes(),
        Format::Png => render::png(&symbol, scale, fg, bg)
            .map_err(|error| Failure::Runtime(format!("cannot create the PNG: {error}")))?,
    };
    write_file(path, &bytes, options.force)
}

fn format_of(path: &Path) -> Result<Format, Failure> {
    match path
        .extension()
        .and_then(OsStr::to_str)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("svg") => Ok(Format::Svg),
        Some("png") => Ok(Format::Png),
        _ => Err(Failure::Usage(format!(
            "cannot tell the format of {}; use a .svg or .png extension",
            path.display()
        ))),
    }
}

fn warn_about_colors(fg: Rgb, bg: Rgb) {
    let ratio = fg.contrast(bg);
    if ratio < MIN_CONTRAST {
        eprintln!("warning: low contrast ({ratio:.1}:1) between {fg} and {bg}; scanners may fail");
    } else if fg.luminance() > bg.luminance() {
        eprintln!("warning: {fg} on {bg} is light on dark; some scanners cannot read that");
    }
}

fn write_file(path: &Path, bytes: &[u8], force: bool) -> Result<(), Failure> {
    let mut open = OpenOptions::new();
    open.write(true);
    if force {
        open.create(true).truncate(true);
    } else {
        open.create_new(true);
    }
    open.open(path)
        .and_then(|mut file| file.write_all(bytes))
        .map_err(|error| {
            Failure::Runtime(if error.kind() == io::ErrorKind::AlreadyExists {
                format!("{} already exists; pass -f to overwrite it", path.display())
            } else {
                format!("cannot write {}: {error}", path.display())
            })
        })
}

fn print(bytes: &[u8]) -> Result<(), Failure> {
    let mut stdout = io::stdout().lock();
    match stdout.write_all(bytes).and_then(|()| stdout.flush()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            Err(Failure::Runtime(format!("cannot write to stdout: {error}")))
        }
        _ => Ok(()),
    }
}

fn read_stdin() -> Result<Vec<u8>, Failure> {
    let mut data = Vec::new();
    io::stdin()
        .lock()
        .take(MAX_STDIN_BYTES)
        .read_to_end(&mut data)
        .map_err(|error| Failure::Runtime(format!("cannot read stdin: {error}")))?;
    Ok(data)
}

fn wifi_password(wifi: &Wifi) -> Result<Option<String>, Failure> {
    if !wifi.password_stdin {
        let from_env = || {
            (wifi.security != Security::Nopass)
                .then(|| std::env::var("QRSMITH_WIFI_PASSWORD").ok())
                .flatten()
        };
        return Ok(wifi.password.clone().or_else(from_env));
    }
    if io::stdin().is_terminal() {
        return Err(Failure::Usage(
            "--password-stdin expects the password to be piped in".into(),
        ));
    }
    String::from_utf8(trim_newline(read_stdin()?))
        .map(Some)
        .map_err(|_| Failure::Usage("the password is not valid UTF-8".into()))
}

fn trim_newline(mut data: Vec<u8>) -> Vec<u8> {
    if data.ends_with(b"\n") {
        data.pop();
        if data.ends_with(b"\r") {
            data.pop();
        }
    }
    data
}
