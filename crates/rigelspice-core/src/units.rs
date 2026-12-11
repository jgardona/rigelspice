//! Engineering values as typed by the user, ngspice number parsing, and engineering formatting.

use std::fmt;

/// A parameter value exactly as the user typed it.
///
/// The text is passed to ngspice unchanged (FR-014). [`Value::numeric`] interprets it with the
/// ngspice number syntax when a numeric value is needed, for example for validation.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Value(String);

impl Value {
    /// Creates a value from text. Surrounding whitespace is removed.
    pub fn new(text: impl Into<String>) -> Self {
        let text: String = text.into();
        Self(text.trim().to_owned())
    }

    /// Returns the text as typed (trimmed).
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns `true` when the value is empty.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns `true` when the value is a bare parameter name such as `rload`: neither a number
    /// nor a brace expression, an ASCII letter or `_` followed by letters, digits or `_`.
    pub fn is_name(&self) -> bool {
        let mut chars = self.0.chars();
        matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    }

    /// Returns `true` when the value is a brace expression such as `{rload}` or `{2*rload}`.
    pub fn is_brace_expression(&self) -> bool {
        self.0.starts_with('{') && self.0.ends_with('}') && braces_balanced(&self.0)
    }

    /// Parses the value with the ngspice number syntax.
    ///
    /// Accepts an optional sign, a decimal mantissa, an optional exponent and an optional
    /// case-insensitive scale suffix (`a f p n u m k meg g t mil`). Letters after the number and
    /// suffix are ignored, as ngspice does (`1kOhm` is 1000). Returns `None` for brace expressions
    /// and for text that does not start with a number.
    pub fn numeric(&self) -> Option<f64> {
        parse_spice_number(&self.0)
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

/// Returns `true` when every `{` in `text` is closed by a matching `}` in order.
pub fn braces_balanced(text: &str) -> bool {
    let mut depth: i32 = 0;
    for ch in text.chars() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

/// Parses a number written in ngspice syntax. See [`Value::numeric`].
pub fn parse_spice_number(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.starts_with('{') {
        return None;
    }
    let bytes = text.as_bytes();
    let mut end = 0;
    if end < bytes.len() && (bytes[end] == b'+' || bytes[end] == b'-') {
        end += 1;
    }
    let mantissa_start = end;
    let mut digits = 0;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
        digits += 1;
    }
    if end < bytes.len() && bytes[end] == b'.' {
        end += 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
            digits += 1;
        }
    }
    if digits == 0 || end == mantissa_start {
        return None;
    }
    // Optional exponent: only when followed by at least one digit.
    if end < bytes.len() && (bytes[end] == b'e' || bytes[end] == b'E') {
        let mut probe = end + 1;
        if probe < bytes.len() && (bytes[probe] == b'+' || bytes[probe] == b'-') {
            probe += 1;
        }
        let exp_digits_start = probe;
        while probe < bytes.len() && bytes[probe].is_ascii_digit() {
            probe += 1;
        }
        if probe > exp_digits_start {
            end = probe;
        }
    }
    let number: f64 = text[..end].parse().ok()?;
    let rest = text[end..].to_ascii_lowercase();
    let scale = if rest.starts_with("meg") {
        1e6
    } else if rest.starts_with("mil") {
        25.4e-6
    } else {
        match rest.chars().next() {
            Some('t') => 1e12,
            Some('g') => 1e9,
            Some('k') => 1e3,
            Some('m') => 1e-3,
            Some('u') => 1e-6,
            Some('n') => 1e-9,
            Some('p') => 1e-12,
            Some('f') => 1e-15,
            Some('a') => 1e-18,
            _ => 1.0,
        }
    };
    Some(number * scale)
}

/// Formats `value` in engineering notation with up to four significant digits and an SI prefix,
/// followed by `unit` (which may be empty). For example `0.0022, "s"` gives `"2.2 ms"`.
///
/// Values beyond the prefixes (1000 T and up, or below 1 a) are written in scientific notation,
/// for example `2.763e19 A`, rather than as a long run of digits before `T`.
pub fn format_engineering(value: f64, unit: &str) -> String {
    if !value.is_finite() {
        return format!("{value} {unit}").trim_end().to_owned();
    }
    if value == 0.0 {
        return format!("0 {unit}").trim_end().to_owned();
    }
    if !(1e-18..999.95e12).contains(&value.abs()) {
        return format_scientific(value, unit);
    }
    const PREFIXES: [(i32, &str); 11] = [
        (12, "T"),
        (9, "G"),
        (6, "M"),
        (3, "k"),
        (0, ""),
        (-3, "m"),
        (-6, "µ"),
        (-9, "n"),
        (-12, "p"),
        (-15, "f"),
        (-18, "a"),
    ];
    let exponent = value.abs().log10().floor() as i32;
    let mut engineering = exponent.div_euclid(3) * 3;
    engineering = engineering.clamp(-18, 12);
    let mut scaled = value / 10f64.powi(engineering);
    // Rounding to four significant digits can carry into the next prefix (999.97 -> 1000).
    let rounded = round_significant(scaled, 4);
    if rounded.abs() >= 1000.0 && engineering < 12 {
        engineering += 3;
        scaled = value / 10f64.powi(engineering);
    }
    let rounded = round_significant(scaled, 4);
    let prefix = PREFIXES
        .iter()
        .find(|(e, _)| *e == engineering)
        .map_or("", |(_, p)| p);
    let mut number = format!("{rounded:.6}");
    if number.contains('.') {
        while number.ends_with('0') {
            number.pop();
        }
        if number.ends_with('.') {
            number.pop();
        }
    }
    format!("{number} {prefix}{unit}").trim_end().to_owned()
}

/// Formats `value` as a mantissa of up to four significant digits and a power of ten, followed by
/// `unit` (which may be empty). For example `2.76312e19, "A"` gives `"2.763e19 A"`.
pub fn format_scientific(value: f64, unit: &str) -> String {
    let text = format!("{value:.3e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let mut mantissa = mantissa.to_owned();
    if mantissa.contains('.') {
        while mantissa.ends_with('0') {
            mantissa.pop();
        }
        if mantissa.ends_with('.') {
            mantissa.pop();
        }
    }
    format!("{mantissa}e{exponent} {unit}")
        .trim_end()
        .to_owned()
}

fn round_significant(value: f64, digits: i32) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    let magnitude = value.abs().log10().floor() as i32;
    let factor = 10f64.powi(digits - 1 - magnitude);
    (value * factor).round() / factor
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * b.abs().max(1.0)
    }

    #[test]
    fn parameter_names() {
        for text in ["rload", "_x", "R_1"] {
            assert!(Value::new(text).is_name(), "{text}");
        }
        for text in ["", "1k", "1meg", "{rload}", "a-b", "-a", "a b"] {
            assert!(!Value::new(text).is_name(), "{text}");
        }
    }

    #[test]
    fn plain_numbers() {
        assert_eq!(parse_spice_number("10"), Some(10.0));
        assert_eq!(parse_spice_number("-2.5"), Some(-2.5));
        assert_eq!(parse_spice_number(".5"), Some(0.5));
        assert_eq!(parse_spice_number("1e3"), Some(1000.0));
        assert_eq!(parse_spice_number("1.5E-3"), Some(1.5e-3));
    }

    #[test]
    fn every_suffix_case_insensitive() {
        let cases = [
            ("1t", 1e12),
            ("1G", 1e9),
            ("1meg", 1e6),
            ("1MEG", 1e6),
            ("1k", 1e3),
            ("1K", 1e3),
            ("1m", 1e-3),
            ("1M", 1e-3),
            ("1u", 1e-6),
            ("1n", 1e-9),
            ("1p", 1e-12),
            ("1f", 1e-15),
            ("1a", 1e-18),
            ("1mil", 25.4e-6),
        ];
        for (text, expected) in cases {
            let got = parse_spice_number(text).expect(text);
            assert!(close(got, expected), "{text}: {got} != {expected}");
        }
    }

    #[test]
    fn trailing_letters_are_ignored() {
        assert_eq!(parse_spice_number("1kOhm"), Some(1000.0));
        assert_eq!(parse_spice_number("5V"), Some(5.0));
        assert!(close(parse_spice_number("4.7uF").unwrap(), 4.7e-6));
        // An 'e' not followed by digits is a trailing letter, not an exponent.
        assert_eq!(parse_spice_number("2e"), Some(2.0));
    }

    #[test]
    fn braces_and_garbage_are_not_numeric() {
        assert_eq!(Value::new("{rload}").numeric(), None);
        assert!(Value::new("{2*rload}").is_brace_expression());
        assert!(!Value::new("{2*rload").is_brace_expression());
        assert_eq!(parse_spice_number("abc"), None);
        assert_eq!(parse_spice_number(""), None);
        assert_eq!(parse_spice_number("-"), None);
    }

    #[test]
    fn value_keeps_text_as_typed() {
        let v = Value::new("  10k ");
        assert_eq!(v.as_str(), "10k");
        assert_eq!(v.to_string(), "10k");
    }

    #[test]
    fn engineering_format() {
        assert_eq!(format_engineering(0.0022, "s"), "2.2 ms");
        assert_eq!(format_engineering(1000.0, "Hz"), "1 kHz");
        assert_eq!(format_engineering(0.0, "V"), "0 V");
        assert_eq!(format_engineering(-1.5e-6, "A"), "-1.5 µA");
        assert_eq!(format_engineering(999.97, "V"), "1 kV");
        assert_eq!(format_engineering(123.456, ""), "123.5");
        assert_eq!(format_engineering(4.4e-3, "s"), "4.4 ms");
    }

    #[test]
    fn engineering_falls_back_to_scientific_beyond_the_prefixes() {
        assert_eq!(format_engineering(2.763e19, "A"), "2.763e19 A");
        assert_eq!(format_engineering(-6e19, "A"), "-6e19 A");
        assert_eq!(format_engineering(999.9e12, "A"), "999.9 TA");
        assert_eq!(format_engineering(999.97e12, "A"), "1e15 A");
        assert_eq!(format_engineering(1e-18, "A"), "1 aA");
        assert_eq!(format_engineering(1.5e-21, "A"), "1.5e-21 A");
        assert_eq!(format_engineering(6e19, ""), "6e19");
    }
}
