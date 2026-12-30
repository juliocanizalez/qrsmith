# qrsmith

[![CI](https://github.com/juliocanizalez/qrsmith/actions/workflows/ci.yml/badge.svg)](https://github.com/juliocanizalez/qrsmith/actions/workflows/ci.yml)
[![Release](https://github.com/juliocanizalez/qrsmith/actions/workflows/release.yml/badge.svg)](https://github.com/juliocanizalez/qrsmith/actions/workflows/release.yml)

A command line QR code generator written in Rust. It prints codes straight to the terminal or writes SVG and PNG
files, and builds the payloads for Wi-Fi networks and contact cards so you do not have to remember their escaping
rules. It exists so that sharing a link or a network password does not require pasting it into a website.

## Quick start

Install from the Homebrew tap (macOS, Apple silicon and Intel), which also installs shell completions:

```sh
brew install juliocanizalez/tap/qrsmith
```

Or build from source with stable Rust (developed with 1.95):

```sh
cargo build --release
./target/release/qrsmith "https://example.com"
```

Prebuilt archives for macOS and x86_64 Linux, with SHA-256 files, are attached to each release.

## Usage

```
$ qrsmith "https://example.com"
█████████████████████████████████
█████████████████████████████████
████ ▄▄▄▄▄ █▄▀ █ ▀ █▀█ ▄▄▄▄▄ ████
████ █   █ █▄ ▄█▀ ▀█▄█ █   █ ████
████ █▄▄▄█ █▀ █ ▀█ ███ █▄▄▄█ ████
████▄▄▄▄▄▄▄█▄▀▄█ █ ▀ █▄▄▄▄▄▄▄████
████ ▀▄▀▀▀▄▄▀▀    ▄▀▄▀▀ █▀▄▀ ████
████▄▀█▄▀ ▄▄▀   ▀▀█▄▀▄█▀▄ ▄█▄████
█████▀▀▄ ▄▄▄ ▀ █ ▄█  █  ███▀ ████
████▄▄▄█▄▄▄▀▄▀█▀ ▄ ▄  ▄▀▀ ▄█▄████
████▄▄██▄█▄▄▀▄███  █ ▄▄▄ ██▄▀████
████ ▄▄▄▄▄ █▄█▄▄█▀█▀ █▄█ ██▀ ████
████ █   █ ██ █▄ ▄█▄▄ ▄▄ █▀ ▄████
████ █▄▄▄█ █▄ █▀ ▄    ▀  ▄█▄▄████
████▄▄▄▄▄▄▄█▄▄▄██▄▄█▄█▄██▄██▄████
█████████████████████████████████
█████████████████████████████████
```

```sh
echo "https://example.com/from-a-pipe" | qrsmith -o link.png
qrsmith "https://example.com" -o link.svg --scale 10 --fg "#0b3d91"
qrsmith wifi --ssid "Guest Network" --password-stdin -o wifi.png < wifi-password.txt
qrsmith vcard --first-name Ada --last-name Example --email ada@example.com -o card.svg
qrsmith completions zsh > _qrsmith
```

Mistakes are reported instead of silently producing something unexpected:

```
$ qrsmith "https://example.com" -o link.png
error: link.png already exists; pass -f to overwrite it
$ qrsmith hi --fg "#999999" -o faint.png
warning: low contrast (2.8:1) between #999999 and #ffffff; scanners may fail
```

| Option | Meaning |
|---|---|
| `-o, --output <path>` | Write `.svg` or `.png`, chosen by extension |
| `-f, --force` | Overwrite an existing file |
| `--ecc L\|M\|Q\|H` | Error correction level, default `M` |
| `--scale <1-64>` | Pixels per module in files, default 8 |
| `--quiet-zone <0-32>` | Border width in modules, default 4 |
| `--invert` | Swap dark and light |
| `--fg`, `--bg` | File colors as `#rgb` or `#rrggbb` |

Input handling:

- With no text, or with `-`, the input is read from stdin and one trailing newline is removed.
- To encode a word that is also a subcommand, use `qrsmith -- wifi`.
- The Wi-Fi password is taken from `--password-stdin`, `--password` or `QRSMITH_WIFI_PASSWORD`. To keep it out of
  your shell history, avoid `--password` and load the value from a file or a password manager instead of typing it.
- Exit status is 0 on success, 1 when the code cannot be produced or written, and 2 for invalid usage.

In a terminal, qrsmith sets white on black itself, so the code scans on light and dark themes. When stdout is piped,
or `NO_COLOR` is set, it prints plain block characters that assume a dark background; add `--invert` for a light one.

## Architecture

```mermaid
flowchart LR
    args[arguments, stdin, env] --> cli[cli.rs]
    cli --> main[main.rs]
    main -->|wifi, vcard| payload[payload.rs]
    main --> qr[qr.rs: symbol + quiet zone]
    payload --> qr
    qr --> render[render.rs]
    render --> term[terminal]
    render --> svg[SVG]
    render --> png[PNG]
```

Encoding is delegated to the `qrcode` crate. The three renderers read the same grid of dark and light modules, so
the quiet zone and inversion behave the same everywhere. Runtime dependencies are `clap`, `clap_complete`, `qrcode`
and `png`. The stripped arm64 macOS binary built with Rust 1.95 is about 0.9 MB.

## Design decisions

- [ADR 0001: encode with the qrcode crate, and force byte mode for non-ASCII input](docs/adr/0001-qrcode-crate.md)
- [ADR 0002: draw terminal output with half blocks and explicit colors](docs/adr/0002-half-block-terminal-rendering.md)
- [ADR 0003: ship prebuilt binaries through the Homebrew tap](docs/adr/0003-prebuilt-binaries-in-the-tap.md)

## Testing

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

The tests run the built binary and decode what it produced with `rqrr`: terminal text is turned back into pixels, PNG
files are read, and SVG files are rasterised with `resvg` first. They cover unicode and binary input, Wi-Fi and vCard
escaping, capacity limits, overwrite protection and exit codes. The script that bumps the Homebrew formula on release
is tested too.

## Known limits

- Wi-Fi supports WPA, WEP and open networks, not enterprise (EAP) authentication.
- Some scanners read an unquoted network name or password made only of hex digits as raw hex. qrsmith does not add
  quotes, because other scanners would treat them as part of the value.
- Non-ASCII text is stored as UTF-8 bytes without an ECI header. Scanners that do not detect UTF-8 may show it wrongly.
- At level `L` a code holds up to 2953 bytes, or 7089 digits. Codes that large need a terminal 185 columns wide.
- The Linux archive is linked against the glibc of the CI runner, so older distributions may need a source build.
- The macOS binaries are not signed or notarised.
- A Wi-Fi code contains the password in clear text. Treat the image like the password.

At larger scale I would split the encoding and rendering into a library crate once a second consumer exists, add
batch generation from a file, publish statically linked Linux builds and attach build provenance to releases.

## License

[MIT](LICENSE)
