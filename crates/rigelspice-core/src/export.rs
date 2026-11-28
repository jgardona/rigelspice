//! Writing plotted data as comma-separated text (spec 003, FR-033), as the export contract of that
//! feature defines it.

use std::io;

/// Writes a table: the X values in the first column and one column per signal, under a header of
/// the given names. Rows are the samples in their order; with a `range` only those whose X lies in
/// it, ends included. Numbers have the shortest digits that read back as the same value; values
/// that are not finite are empty cells.
///
/// # Errors
///
/// The first error of the writer.
pub fn write_csv(
    out: &mut impl io::Write,
    x: (&str, &[f64]),
    columns: &[(String, &[f64])],
    range: Option<(f64, f64)>,
) -> io::Result<()> {
    let names = std::iter::once(x.0).chain(columns.iter().map(|(name, _)| name.as_str()));
    for (i, name) in names.enumerate() {
        if i > 0 {
            out.write_all(b",")?;
        }
        if name.contains([',', '"', '\n', '\r']) {
            write!(out, "\"{}\"", name.replace('"', "\"\""))?;
        } else {
            out.write_all(name.as_bytes())?;
        }
    }
    out.write_all(b"\n")?;
    let (low, high) = range.map_or((f64::NEG_INFINITY, f64::INFINITY), |(a, b)| {
        (a.min(b), a.max(b))
    });
    for (row, &at) in x.1.iter().enumerate() {
        if range.is_some() && !(low..=high).contains(&at) {
            continue;
        }
        write_number(out, at)?;
        for (_, values) in columns {
            out.write_all(b",")?;
            if let Some(&value) = values.get(row) {
                write_number(out, value)?;
            }
        }
        out.write_all(b"\n")?;
    }
    Ok(())
}

/// Writes the shortest digits that read back as `value`: as a plain decimal number for ordinary
/// sizes, which is easier to read, and with an exponent for very large and small ones. Nothing
/// for a value that is not finite.
fn write_number(out: &mut impl io::Write, value: f64) -> io::Result<()> {
    if !value.is_finite() {
        Ok(())
    } else if value == 0.0 || (1e-5..1e17).contains(&value.abs()) {
        write!(out, "{value}")
    } else {
        write!(out, "{value:e}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(
        x: (&str, &[f64]),
        columns: &[(String, &[f64])],
        range: Option<(f64, f64)>,
    ) -> String {
        let mut out = Vec::new();
        write_csv(&mut out, x, columns, range).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn header_and_rows() {
        let (a, b) = ([1.0, 2.5], [0.001, -3.0]);
        let text = written(
            ("time (s)", &[0.0, 1e-3]),
            &[("v(a) (V)".into(), &a), ("i(v1) (A)".into(), &b)],
            None,
        );
        assert_eq!(
            text,
            "time (s),v(a) (V),i(v1) (A)\n0,1,0.001\n0.001,2.5,-3\n"
        );
    }

    #[test]
    fn names_with_commas_quotes_and_line_breaks_are_quoted() {
        let y = [1.0];
        let text = written(
            ("x", &[0.0]),
            &[
                ("v(a,b) (V)".into(), &y),
                ("say \"hi\"".into(), &y),
                ("two\nlines".into(), &y),
            ],
            None,
        );
        assert!(
            text.starts_with("x,\"v(a,b) (V)\",\"say \"\"hi\"\"\",\"two\nlines\"\n"),
            "{text}"
        );
    }

    #[test]
    fn numbers_read_back_exactly_and_briefly() {
        let values = [
            1.0 / 3.0,
            -0.0,
            1e-300,
            6.022_140_76e23,
            f64::MAX,
            f64::MIN_POSITIVE,
            0.1 + 0.2,
            123_456.0,
        ];
        let text = written(("x", &values), &[], None);
        for (line, value) in text.lines().skip(1).zip(values) {
            let back: f64 = line.parse().unwrap();
            assert_eq!(back.to_bits(), value.to_bits(), "{line}");
            assert!(line.len() <= 24, "{line}");
        }
    }

    #[test]
    fn values_that_are_not_finite_are_empty_cells() {
        let y = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
        let text = written(("x", &[1.0, 2.0, 3.0]), &[("y".into(), &y)], None);
        assert_eq!(text, "x,y\n1,\n2,\n3,\n");
    }

    #[test]
    fn rows_keep_their_order_and_a_range_filters_them() {
        let y = [10.0, 20.0, 30.0, 40.0, 50.0];
        let x = [5.0, 4.0, 3.0, 2.0, 1.0];
        let all = written(("x", &x), &[("y".into(), &y)], None);
        assert_eq!(all, "x,y\n5,10\n4,20\n3,30\n2,40\n1,50\n");
        // Ends included, nothing interpolated, whichever way round the range is given.
        for range in [(2.0, 3.5), (3.5, 2.0)] {
            let part = written(("x", &x), &[("y".into(), &y)], Some(range));
            assert_eq!(part, "x,y\n3,30\n2,40\n");
        }
        let none = written(("x", &x), &[("y".into(), &y)], Some((7.0, 8.0)));
        assert_eq!(none, "x,y\n");
    }

    #[test]
    fn a_short_column_leaves_cells_empty() {
        let y = [1.0];
        let text = written(("x", &[1.0, 2.0]), &[("y".into(), &y)], None);
        assert_eq!(text, "x,y\n1,1\n2,\n");
    }

    #[test]
    fn a_failing_writer_returns_its_error() {
        struct Full;
        impl io::Write for Full {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("disk full"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let error = write_csv(&mut Full, ("x", &[1.0]), &[], None).unwrap_err();
        assert_eq!(error.to_string(), "disk full");
    }
}
