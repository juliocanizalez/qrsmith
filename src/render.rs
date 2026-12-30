use std::fmt;
use std::str::FromStr;

use crate::qr::Symbol;

const ANSI_WHITE_ON_BLACK: &str = "\x1b[38;5;231;48;5;16m";
const ANSI_RESET: &str = "\x1b[0m";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb([u8; 3]);

impl Rgb {
    pub const BLACK: Self = Self([0, 0, 0]);
    pub const WHITE: Self = Self([255, 255, 255]);

    pub fn luminance(self) -> f64 {
        let [r, g, b] = self.0.map(|channel| {
            let c = f64::from(channel) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    pub fn contrast(self, other: Self) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

impl FromStr for Rgb {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, String> {
        let invalid = || format!("'{value}' is not a color; use #rgb or #rrggbb");
        let hex = value.strip_prefix('#').unwrap_or(value);
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid());
        }
        let hex = match hex.len() {
            3 => hex.chars().flat_map(|c| [c, c]).collect(),
            6 => hex.to_string(),
            _ => return Err(invalid()),
        };
        let number = u32::from_str_radix(&hex, 16).map_err(|_| invalid())?;
        let [_, r, g, b] = number.to_be_bytes();
        Ok(Self([r, g, b]))
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [r, g, b] = self.0;
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

pub fn terminal(symbol: &Symbol, invert: bool, ansi: bool) -> String {
    let lit = |x, y| !symbol.is_dark(x, y) ^ invert;
    let size = symbol.size();
    let mut out = String::new();
    for y in (0..size).step_by(2) {
        if ansi {
            out.push_str(ANSI_WHITE_ON_BLACK);
        }
        for x in 0..size {
            out.push(match (lit(x, y), lit(x, y + 1)) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        if ansi {
            out.push_str(ANSI_RESET);
        }
        out.push('\n');
    }
    out
}

pub fn svg(symbol: &Symbol, scale: usize, fg: Rgb, bg: Rgb) -> String {
    let size = symbol.size();
    let pixels = size * scale;
    let mut path = String::new();
    for y in 0..size {
        let mut x = 0;
        while x < size {
            let start = x;
            while x < size && symbol.is_dark(x, y) {
                x += 1;
            }
            if x > start {
                let run = x - start;
                path.push_str(&format!("M{start} {y}h{run}v1h-{run}z"));
            } else {
                x += 1;
            }
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{pixels}\" height=\"{pixels}\" \
         viewBox=\"0 0 {size} {size}\" shape-rendering=\"crispEdges\">\
         <rect width=\"{size}\" height=\"{size}\" fill=\"{bg}\"/>\
         <path fill=\"{fg}\" d=\"{path}\"/></svg>\n"
    )
}

pub fn png(symbol: &Symbol, scale: usize, fg: Rgb, bg: Rgb) -> Result<Vec<u8>, png::EncodingError> {
    let pixels = symbol.size() * scale;
    let row_bytes = pixels.div_ceil(8);
    let mut image = Vec::with_capacity(row_bytes * pixels);
    let mut row = vec![0u8; row_bytes];
    for y in 0..symbol.size() {
        row.fill(0);
        for x in 0..pixels {
            if symbol.is_dark(x / scale, y) {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        for _ in 0..scale {
            image.extend_from_slice(&row);
        }
    }

    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, pixels as u32, pixels as u32);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::One);
    encoder.set_palette([bg.0, fg.0].concat());
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&image)?;
    writer.finish()?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use qrcode::EcLevel;

    use super::*;

    #[test]
    fn forces_white_on_black_on_every_line_of_a_tty() {
        let symbol = Symbol::encode(b"hello", EcLevel::M, 4).unwrap();
        let colored = terminal(&symbol, false, true);
        assert!(
            colored
                .lines()
                .all(|line| line.starts_with(ANSI_WHITE_ON_BLACK) && line.ends_with(ANSI_RESET))
        );
        assert_eq!(
            colored
                .replace(ANSI_WHITE_ON_BLACK, "")
                .replace(ANSI_RESET, ""),
            terminal(&symbol, false, false)
        );
    }
}
