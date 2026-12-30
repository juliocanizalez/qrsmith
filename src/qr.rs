use qrcode::bits::Bits;
use qrcode::types::QrError;
use qrcode::{Color, EcLevel, QrCode, Version};

pub struct Symbol {
    modules: Vec<bool>,
    width: usize,
    quiet: usize,
}

impl Symbol {
    pub fn encode(data: &[u8], level: EcLevel, quiet: usize) -> Result<Self, QrError> {
        let code = if data.is_ascii() {
            QrCode::with_error_correction_level(data, level)?
        } else {
            encode_bytes(data, level)?
        };
        Ok(Self {
            modules: code.to_colors().iter().map(|&c| c == Color::Dark).collect(),
            width: code.width(),
            quiet,
        })
    }

    pub fn size(&self) -> usize {
        self.width + 2 * self.quiet
    }

    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        let inner = self.quiet..self.quiet + self.width;
        inner.contains(&x)
            && inner.contains(&y)
            && self.modules[(y - self.quiet) * self.width + x - self.quiet]
    }
}

fn encode_bytes(data: &[u8], level: EcLevel) -> Result<QrCode, QrError> {
    for version in 1..=40 {
        let mut bits = Bits::new(Version::Normal(version));
        let fits = bits
            .push_byte_data(data)
            .and_then(|()| bits.push_terminator(level));
        if fits.is_ok() {
            return QrCode::with_bits(bits, level);
        }
    }
    Err(QrError::DataTooLong)
}
