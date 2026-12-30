use std::path::PathBuf;

use clap::{ArgGroup, Args, Parser, Subcommand, ValueEnum, value_parser};
use clap_complete::Shell;

use crate::render::Rgb;

#[derive(Parser)]
#[command(
    name = "qrsmith",
    version,
    about = "QR codes in the terminal or as SVG and PNG files",
    after_help = "To encode a word that is also a subcommand, use: qrsmith -- wifi"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    #[arg(help = "Text to encode; use '-' or a pipe to read stdin")]
    pub text: Option<String>,

    #[command(flatten)]
    pub options: Options,
}

#[derive(Args)]
pub struct Options {
    #[arg(
        short,
        long,
        global = true,
        help = "Write an .svg or .png file instead of printing"
    )]
    pub output: Option<PathBuf>,

    #[arg(short, long, global = true, help = "Overwrite an existing output file")]
    pub force: bool,

    #[arg(
        long,
        global = true,
        value_enum,
        ignore_case = true,
        default_value = "M",
        help = "Error correction level"
    )]
    pub ecc: Ecc,

    #[arg(
        long,
        global = true,
        value_name = "PIXELS",
        value_parser = value_parser!(u32).range(1..=64),
        help = "Pixels per module in files [default: 8]"
    )]
    pub scale: Option<u32>,

    #[arg(
        long,
        global = true,
        value_name = "MODULES",
        value_parser = value_parser!(u32).range(0..=32),
        default_value_t = 4,
        help = "Width of the empty border"
    )]
    pub quiet_zone: u32,

    #[arg(long, global = true, help = "Swap dark and light")]
    pub invert: bool,

    #[arg(
        long,
        global = true,
        value_name = "HEX",
        help = "Foreground color in files [default: #000000]"
    )]
    pub fg: Option<Rgb>,

    #[arg(
        long,
        global = true,
        value_name = "HEX",
        help = "Background color in files [default: #ffffff]"
    )]
    pub bg: Option<Rgb>,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Ecc {
    #[value(name = "L")]
    Low,
    #[value(name = "M")]
    Medium,
    #[value(name = "Q")]
    Quartile,
    #[value(name = "H")]
    High,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "QR code that joins a Wi-Fi network")]
    Wifi(Wifi),
    #[command(about = "QR code for a contact card (vCard 3.0)")]
    Vcard(Vcard),
    #[command(about = "Print a shell completion script")]
    Completions { shell: Shell },
}

#[derive(Args)]
pub struct Wifi {
    #[arg(long, help = "Network name")]
    pub ssid: String,

    #[arg(long, value_enum, default_value = "wpa", help = "Network security")]
    pub security: Security,

    #[arg(
        long,
        allow_hyphen_values = true,
        help = "Network password; shows up in shell history, so prefer the \
                QRSMITH_WIFI_PASSWORD environment variable or --password-stdin"
    )]
    pub password: Option<String>,

    #[arg(
        long,
        conflicts_with = "password",
        help = "Read the password from stdin"
    )]
    pub password_stdin: bool,

    #[arg(long, help = "The network does not broadcast its name")]
    pub hidden: bool,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum Security {
    Wpa,
    Wep,
    Nopass,
}

#[derive(Args)]
#[command(group(ArgGroup::new("person").required(true).multiple(true).args(["first_name", "last_name"])))]
pub struct Vcard {
    #[arg(long, help = "Given name")]
    pub first_name: Option<String>,
    #[arg(long, help = "Family name")]
    pub last_name: Option<String>,
    #[arg(long, help = "Phone number")]
    pub phone: Option<String>,
    #[arg(long, help = "Email address")]
    pub email: Option<String>,
    #[arg(long, help = "Organization")]
    pub org: Option<String>,
    #[arg(long, help = "Job title")]
    pub title: Option<String>,
    #[arg(long, help = "Web address")]
    pub url: Option<String>,
}
