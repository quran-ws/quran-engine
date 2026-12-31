//! Colours written as text. Every wrapper reads a colour string through this one parser.
use crate::Rgba;

/// A colour string as 0xRRGGBBAA, and whether it states its alpha. The forms are `#rgb`,
/// `#rgba`, `#rrggbb` and `#rrggbbaa`, in hexadecimal digits of either case; a form without
/// alpha is opaque. `None` for any other string, spaces included.
pub fn parse_color(s: &str) -> Option<(Rgba, bool)> {
    let h = s.strip_prefix('#')?.as_bytes();
    if !h.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let digit = |i: usize| (h[i] as char).to_digit(16).unwrap_or(0);
    let value = |n: usize, wide: bool| {
        (0..n).fold(0u32, |v, i| match wide {
            true => (v << 8) | (digit(i) * 17),
            false => (v << 4) | digit(i),
        })
    };
    match h.len() {
        3 => Some(((value(3, true) << 8) | 0xff, false)),
        4 => Some((value(4, true), true)),
        6 => Some(((value(6, false) << 8) | 0xff, false)),
        8 => Some((value(8, false), true)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_color;

    #[test]
    fn the_four_forms_and_nothing_else() {
        assert_eq!(parse_color("#f00"), Some((0xff00_00ff, false)));
        assert_eq!(parse_color("#F00f"), Some((0xff00_00ff, true)));
        assert_eq!(parse_color("#1a73e8"), Some((0x1a73_e8ff, false)));
        assert_eq!(parse_color("#1a73e880"), Some((0x1a73_e880, true)));
        for bad in ["", "#", "f00", "#12345", "#1234567", "#123456789", "#zzz", "red", " #f00", "#f00 ", "#+f0", "#ف00"]
        {
            assert_eq!(parse_color(bad), None, "{bad:?}");
        }
    }
}
