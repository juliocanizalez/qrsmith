#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use resvg::{tiny_skia, usvg};

pub fn command(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_qrsmith"));
    command
        .args(args)
        .env_remove("QRSMITH_WIFI_PASSWORD")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

pub fn run(args: &[&str]) -> Output {
    command(args).output().unwrap()
}

pub fn run_with_stdin(args: &[&str], input: &[u8]) -> Output {
    let mut child = command(args).stdin(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

pub fn temp_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub struct Decoded {
    pub bytes: Vec<u8>,
    pub ecc_level: u16,
    pub mode: u8,
}

pub fn decode(width: usize, height: usize, gray: impl Fn(usize, usize) -> u8) -> Decoded {
    let mut image = rqrr::PreparedImage::prepare_from_greyscale(width, height, gray);
    let grids = image.detect_grids();
    assert_eq!(grids.len(), 1, "expected exactly one QR code");
    let mut bytes = Vec::new();
    let meta = grids[0].decode_to(&mut bytes).unwrap();
    let (_, raw) = grids[0].get_raw_data().unwrap();
    Decoded {
        bytes,
        ecc_level: meta.ecc_level,
        mode: (raw.data[0] >> 4) ^ mask_of_mode_indicator(meta.version.0, meta.mask),
    }
}

fn mask_of_mode_indicator(version: usize, mask: u16) -> u8 {
    let edge = version * 4 + 16;
    let modules = [(0, 0), (1, 0), (0, 1), (1, 1)];
    modules.into_iter().fold(0, |bits, (left, up)| {
        let (x, y) = (edge - left, edge - up);
        let masked = match mask {
            0 => (x + y) % 2 == 0,
            1 => y % 2 == 0,
            2 => x % 3 == 0,
            3 => (x + y) % 3 == 0,
            4 => (y / 2 + x / 3) % 2 == 0,
            5 => (x * y) % 2 + (x * y) % 3 == 0,
            6 => ((x * y) % 2 + (x * y) % 3) % 2 == 0,
            _ => ((x * y) % 3 + (x + y) % 2) % 2 == 0,
        };
        (bits << 1) | u8::from(masked)
    })
}

pub fn read_png(path: &Path) -> (usize, Vec<[u8; 3]>) {
    let file = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    assert_eq!(info.width, info.height);
    let pixels = buffer[..info.buffer_size()]
        .chunks_exact(3)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    (info.width as usize, pixels)
}

pub fn decode_png(path: &Path) -> Decoded {
    let (size, pixels) = read_png(path);
    decode(size, size, |x, y| pixels[y * size + x][0])
}

pub fn decode_svg(path: &Path) -> Decoded {
    let source = std::fs::read(path).unwrap();
    let tree = usvg::Tree::from_data(
        &source,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )
    .unwrap();
    let size = tree.size().to_int_size();
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height()).unwrap();
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    let width = size.width() as usize;
    decode(width, size.height() as usize, |x, y| {
        pixmap.data()[(y * width + x) * 4]
    })
}

#[derive(Clone, Copy)]
pub enum Theme {
    Dark,
    Light,
}

pub fn decode_terminal(text: &str, theme: Theme) -> Decoded {
    const ZOOM: usize = 4;
    let mut rows = Vec::new();
    for line in text.lines() {
        let halves: Vec<(bool, bool)> = line
            .chars()
            .map(|c| match c {
                '█' => (true, true),
                '▀' => (true, false),
                '▄' => (false, true),
                ' ' => (false, false),
                other => panic!("unexpected character {other:?}"),
            })
            .collect();
        rows.push(halves.iter().map(|h| h.0).collect::<Vec<_>>());
        rows.push(halves.iter().map(|h| h.1).collect::<Vec<_>>());
    }
    let (text_color, background) = match theme {
        Theme::Dark => (255, 0),
        Theme::Light => (0, 255),
    };
    let margin = 4 * ZOOM;
    let width = rows[0].len() * ZOOM + 2 * margin;
    let height = rows.len() * ZOOM + 2 * margin;
    decode(width, height, |x, y| {
        let cell = x
            .checked_sub(margin)
            .zip(y.checked_sub(margin))
            .and_then(|(x, y)| rows.get(y / ZOOM)?.get(x / ZOOM));
        match cell {
            Some(true) => text_color,
            _ => background,
        }
    })
}
