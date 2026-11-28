//! Reader for ngspice raw files (binary and ASCII, real and complex, several plots).
//!
//! Format, as written by `ngspice -b -r file`: a text header (`Title:`, `Date:`, `Plotname:`,
//! `Flags:`, `No. Variables:`, `No. Points:`, `Variables:` followed by one line per variable)
//! and then either `Binary:` followed by little-endian `f64` values, point-major, or `Values:`
//! followed by text records. Complex plots store each value as (re, im). Several plots follow
//! each other in one file.

use thiserror::Error;

use super::results::{AnalysisKind, Complex64, PlotData, Quantity, ResultSet, Vector, VectorData};

/// Errors of the raw file reader.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum RawError {
    /// The file ended before all points of a plot were read.
    #[error("plot {plot} is truncated: expected {expected_points} points")]
    Truncated {
        /// Index of the plot in the file.
        plot: usize,
        /// Number of points announced by the header.
        expected_points: usize,
    },
    /// A header line is missing or malformed.
    #[error("bad raw file header: {line}")]
    BadHeader {
        /// The offending line or a description.
        line: String,
    },
    /// The `Flags:` line contains an unsupported flag.
    #[error("unsupported raw file flag '{0}'")]
    UnsupportedFlag(String),
    /// The file contains no plot.
    #[error("the raw file contains no plot")]
    Empty,
}

struct Header {
    plot_name: String,
    complex: bool,
    n_vars: usize,
    n_points: usize,
    vars: Vec<(String, Quantity)>,
}

/// Reads every plot of a raw file.
///
/// # Errors
///
/// Returns a [`RawError`] when the header is malformed, a flag is unsupported, or the data is
/// shorter than announced.
pub fn read_raw(bytes: &[u8]) -> Result<ResultSet, RawError> {
    let mut pos = 0;
    let mut plots = Vec::new();
    loop {
        skip_blank_lines(bytes, &mut pos);
        if pos >= bytes.len() {
            break;
        }
        let (header, binary) = read_header(bytes, &mut pos)?;
        let plot_index = plots.len();
        let columns = if binary {
            read_binary(bytes, &mut pos, &header, plot_index)?
        } else {
            read_ascii(bytes, &mut pos, &header, plot_index)?
        };
        plots.push(build_plot(header, columns));
    }
    if plots.is_empty() {
        return Err(RawError::Empty);
    }
    Ok(ResultSet { plots })
}

fn skip_blank_lines(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}

fn next_line<'a>(bytes: &'a [u8], pos: &mut usize) -> Option<&'a str> {
    if *pos >= bytes.len() {
        return None;
    }
    let start = *pos;
    while *pos < bytes.len() && bytes[*pos] != b'\n' {
        *pos += 1;
    }
    let end = *pos;
    if *pos < bytes.len() {
        *pos += 1;
    }
    let line = &bytes[start..end];
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    Some(std::str::from_utf8(line).unwrap_or(""))
}

fn bad(line: &str) -> RawError {
    RawError::BadHeader {
        line: line.to_owned(),
    }
}

fn read_header(bytes: &[u8], pos: &mut usize) -> Result<(Header, bool), RawError> {
    let mut plot_name = String::new();
    let mut complex = false;
    let mut n_vars: Option<usize> = None;
    let mut n_points: Option<usize> = None;
    let mut vars = Vec::new();
    loop {
        let line = next_line(bytes, pos).ok_or_else(|| bad("unexpected end of header"))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("binary:") || lower.starts_with("values:") {
            let binary = lower.starts_with("binary:");
            let n_vars = n_vars.ok_or_else(|| bad("missing 'No. Variables'"))?;
            let n_points = n_points.ok_or_else(|| bad("missing 'No. Points'"))?;
            if vars.len() != n_vars || n_vars == 0 {
                return Err(bad(&format!(
                    "expected {n_vars} variables, found {}",
                    vars.len()
                )));
            }
            return Ok((
                Header {
                    plot_name,
                    complex,
                    n_vars,
                    n_points,
                    vars,
                },
                binary,
            ));
        }
        if let Some(rest) = strip_key(trimmed, "plotname:") {
            plot_name = rest.to_owned();
        } else if let Some(rest) = strip_key(trimmed, "flags:") {
            for flag in rest.split_whitespace() {
                match flag.to_ascii_lowercase().as_str() {
                    "real" => complex = false,
                    "complex" => complex = true,
                    "padded" => {}
                    other => return Err(RawError::UnsupportedFlag(other.to_owned())),
                }
            }
        } else if let Some(rest) = strip_key(trimmed, "no. variables:") {
            n_vars = Some(rest.trim().parse().map_err(|_| bad(line))?);
        } else if let Some(rest) = strip_key(trimmed, "no. points:") {
            n_points = Some(rest.trim().parse().map_err(|_| bad(line))?);
        } else if lower.starts_with("variables:") {
            let count = n_vars.ok_or_else(|| bad("'Variables:' before 'No. Variables'"))?;
            // Some writers put the first variable on the same line.
            let inline = trimmed["variables:".len()..].trim();
            if !inline.is_empty() {
                vars.push(parse_var(inline)?);
            }
            while vars.len() < count {
                let var_line =
                    next_line(bytes, pos).ok_or_else(|| bad("unexpected end of variables"))?;
                if var_line.trim().is_empty() {
                    continue;
                }
                vars.push(parse_var(var_line)?);
            }
        }
        // Title, Date, Command, Option and unknown lines are ignored.
    }
}

fn strip_key<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    if line.len() >= key.len() && line[..key.len()].eq_ignore_ascii_case(key) {
        Some(line[key.len()..].trim())
    } else {
        None
    }
}

fn parse_var(line: &str) -> Result<(String, Quantity), RawError> {
    let mut parts = line.split_whitespace();
    let _index = parts.next().ok_or_else(|| bad(line))?;
    let name = parts.next().ok_or_else(|| bad(line))?;
    let kind = parts.next().unwrap_or("unknown");
    Ok((name.to_owned(), Quantity::from_type(kind)))
}

/// Column-major values, one column per variable. Real data is read straight into `f64` columns,
/// without a complex intermediate, which halves memory and time on large results.
enum Columns {
    Real(Vec<Vec<f64>>),
    Complex(Vec<Vec<Complex64>>),
}

impl Columns {
    fn new(h: &Header) -> Self {
        if h.complex {
            Columns::Complex(vec![Vec::with_capacity(h.n_points); h.n_vars])
        } else {
            Columns::Real(vec![Vec::with_capacity(h.n_points); h.n_vars])
        }
    }

    fn into_data(self) -> Vec<VectorData> {
        match self {
            Columns::Real(c) => c.into_iter().map(VectorData::Real).collect(),
            Columns::Complex(c) => c.into_iter().map(VectorData::Complex).collect(),
        }
    }
}

fn read_binary(
    bytes: &[u8],
    pos: &mut usize,
    h: &Header,
    plot: usize,
) -> Result<Columns, RawError> {
    let per_value = if h.complex { 16 } else { 8 };
    let needed = h.n_points * h.n_vars * per_value;
    if bytes.len() - *pos < needed {
        return Err(RawError::Truncated {
            plot,
            expected_points: h.n_points,
        });
    }
    let data = &bytes[*pos..*pos + needed];
    let mut columns = Columns::new(h);
    match &mut columns {
        Columns::Real(cols) => {
            for row in data.chunks_exact(8 * h.n_vars) {
                let (values, _) = row.as_chunks::<8>();
                for (column, value) in cols.iter_mut().zip(values) {
                    column.push(f64::from_le_bytes(*value));
                }
            }
        }
        Columns::Complex(cols) => {
            for row in data.chunks_exact(16 * h.n_vars) {
                let (values, _) = row.as_chunks::<16>();
                for (column, value) in cols.iter_mut().zip(values) {
                    let (re, im) = value.split_at(8);
                    let mut b = [0u8; 8];
                    b.copy_from_slice(re);
                    let re = f64::from_le_bytes(b);
                    b.copy_from_slice(im);
                    column.push(Complex64::new(re, f64::from_le_bytes(b)));
                }
            }
        }
    }
    *pos += needed;
    Ok(columns)
}

fn read_ascii(bytes: &[u8], pos: &mut usize, h: &Header, plot: usize) -> Result<Columns, RawError> {
    let truncated = || RawError::Truncated {
        plot,
        expected_points: h.n_points,
    };
    let mut columns = Columns::new(h);
    let mut tokens: Vec<String> = Vec::new();
    for _ in 0..h.n_points {
        // Each record: point index, then one value per variable, spread over lines.
        while tokens.len() < h.n_vars + 1 {
            let line = next_line(bytes, pos).ok_or_else(truncated)?;
            tokens.extend(line.split_whitespace().map(str::to_owned));
        }
        let record: Vec<String> = tokens.drain(..=h.n_vars).collect();
        for (i, token) in record.iter().skip(1).enumerate() {
            let value = parse_ascii_value(token).ok_or_else(|| bad(token))?;
            match &mut columns {
                Columns::Real(c) => c[i].push(value.re),
                Columns::Complex(c) => c[i].push(value),
            }
        }
    }
    Ok(columns)
}

fn parse_ascii_value(token: &str) -> Option<Complex64> {
    match token.split_once(',') {
        Some((re, im)) => Some(Complex64::new(re.parse().ok()?, im.parse().ok()?)),
        None => Some(Complex64::new(token.parse().ok()?, 0.0)),
    }
}

fn build_plot(h: Header, columns: Columns) -> PlotData {
    let mut vectors: Vec<Vector> = h
        .vars
        .into_iter()
        .zip(columns.into_data())
        .map(|((name, quantity), data)| Vector {
            name,
            quantity,
            data,
        })
        .collect();
    let scale = vectors.remove(0);
    PlotData {
        analysis: AnalysisKind::from_plot_name(&h.plot_name),
        name: h.plot_name,
        scale,
        vectors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ascii_raw(flags: &str, values: &str, points: usize) -> Vec<u8> {
        format!(
            "Title: t\nDate: today\nPlotname: Transient Analysis\nFlags: {flags}\n\
             No. Variables: 2\nNo. Points: {points}\nVariables:\n\t0\ttime\ttime\n\
             \t1\tv(out)\tvoltage\nValues:\n{values}"
        )
        .into_bytes()
    }

    #[test]
    fn ascii_real() {
        let raw = ascii_raw("real", " 0\t0.0\n\t1.0\n 1\t1e-3\n\t2.0\n", 2);
        let rs = read_raw(&raw).unwrap();
        let plot = &rs.plots[0];
        assert_eq!(plot.analysis, AnalysisKind::Transient);
        assert_eq!(plot.scale.quantity, Quantity::Time);
        assert_eq!(
            plot.vector("V(OUT)").unwrap().data,
            VectorData::Real(vec![1.0, 2.0])
        );
    }

    #[test]
    fn ascii_complex() {
        let raw = ascii_raw("complex", " 0\t1,0\n\t0.5,-0.5\n", 1);
        let rs = read_raw(&raw).unwrap();
        assert_eq!(
            rs.plots[0].vectors[0].data,
            VectorData::Complex(vec![Complex64::new(0.5, -0.5)])
        );
    }

    #[test]
    fn binary_real_and_truncation() {
        let mut raw = b"Plotname: DC transfer characteristic\nFlags: real\nNo. Variables: 2\n\
No. Points: 2\nVariables:\n\t0\tv-sweep\tvoltage\n\t1\tv(a)\tvoltage\nBinary:\n"
            .to_vec();
        for v in [0.0f64, 10.0, 1.0, 20.0] {
            raw.extend_from_slice(&v.to_le_bytes());
        }
        let rs = read_raw(&raw).unwrap();
        assert_eq!(rs.plots[0].analysis, AnalysisKind::DcSweep);
        assert_eq!(
            rs.plots[0].vectors[0].data,
            VectorData::Real(vec![10.0, 20.0])
        );
        raw.truncate(raw.len() - 8);
        assert_eq!(
            read_raw(&raw),
            Err(RawError::Truncated {
                plot: 0,
                expected_points: 2
            })
        );
    }

    #[test]
    fn unknown_flag_and_empty() {
        let raw = ascii_raw("real weird", "", 0);
        assert_eq!(
            read_raw(&raw),
            Err(RawError::UnsupportedFlag("weird".into()))
        );
        assert_eq!(read_raw(b""), Err(RawError::Empty));
    }
}
