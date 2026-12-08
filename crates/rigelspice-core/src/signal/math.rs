//! Math signals: expressions over result signals (spec 003, FR-026 to FR-029), with the grammar
//! and unit rules of the math expression contract of that feature.

use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::sim::{Complex64, PlotData, Vector, VectorData};
use crate::units::parse_spice_number;

use super::unit::Unit;

/// Why an expression cannot be used. Positions count characters from 1.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MathError {
    /// Nothing was written.
    #[error("the expression is empty")]
    Empty,
    /// A character that cannot stand there.
    #[error("unexpected character '{found}' at position {position}")]
    UnexpectedCharacter {
        /// The character.
        found: char,
        /// Its position.
        position: usize,
    },
    /// The expression stops too early.
    #[error("unexpected end of the expression at position {position}")]
    UnexpectedEnd {
        /// One past the last character.
        position: usize,
    },
    /// A parenthesis is not closed.
    #[error("missing parenthesis at position {position}")]
    MissingParenthesis {
        /// Where `)` was expected.
        position: usize,
    },
    /// Something that starts like a number but is none.
    #[error("invalid number at position {position}")]
    InvalidNumber {
        /// Where the number starts.
        position: usize,
    },
    /// The results have no such signal.
    #[error("unknown signal '{name}' at position {position}")]
    UnknownSignal {
        /// The name as written.
        name: String,
        /// Where it starts.
        position: usize,
    },
    /// The signal is the voltage of a node without a label, so it is not offered.
    #[error("cannot use '{name}' at position {position}: the node needs a label")]
    UnlabeledNode {
        /// The name as written.
        name: String,
        /// Where it starts.
        position: usize,
    },
    /// The signal is inside a subcircuit or device, so only a script reaches it.
    #[error(
        "cannot use '{name}' at position {position}: it is inside a subcircuit or device; copy \
         it in a script to use it"
    )]
    Inside {
        /// The name as written.
        name: String,
        /// Where it starts.
        position: usize,
    },
    /// Longer or more deeply nested than can be evaluated.
    #[error("the expression is too long")]
    TooLong,
    /// Another signal has the name.
    #[error("the name '{0}' is already in use")]
    NameInUse(String),
}

/// Longest expression that is parsed, in characters; it also bounds how deep it can nest.
const MAX_LENGTH: usize = 1000;

/// A parsed expression.
#[derive(Clone, Debug, PartialEq)]
pub struct Expression {
    root: Node,
}

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Number(f64),
    /// A result signal as written, and where.
    Signal {
        name: String,
        position: usize,
    },
    Negate(Box<Node>),
    Abs(Box<Node>),
    Binary(Operator, Box<Node>, Box<Node>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

/// Reads the characters of an expression.
struct Parser {
    chars: Vec<char>,
    at: usize,
}

impl Parser {
    /// The next character that is not a space, without taking it.
    fn peek(&mut self) -> Option<char> {
        while self.chars.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
        self.chars.get(self.at).copied()
    }

    /// The position of the next character, counted from 1.
    fn position(&self) -> usize {
        self.at + 1
    }

    fn end(&self) -> MathError {
        MathError::UnexpectedEnd {
            position: self.chars.len() + 1,
        }
    }

    fn close(&mut self) -> Result<(), MathError> {
        if self.peek() == Some(')') {
            self.at += 1;
            Ok(())
        } else {
            Err(MathError::MissingParenthesis {
                position: self.position(),
            })
        }
    }

    fn expression(&mut self) -> Result<Node, MathError> {
        let mut node = self.term()?;
        loop {
            let operator = match self.peek() {
                Some('+') => Operator::Add,
                Some('-') => Operator::Subtract,
                _ => return Ok(node),
            };
            self.at += 1;
            node = Node::Binary(operator, Box::new(node), Box::new(self.term()?));
        }
    }

    fn term(&mut self) -> Result<Node, MathError> {
        let mut node = self.factor()?;
        loop {
            let operator = match self.peek() {
                Some('*') => Operator::Multiply,
                Some('/') => Operator::Divide,
                _ => return Ok(node),
            };
            self.at += 1;
            node = Node::Binary(operator, Box::new(node), Box::new(self.factor()?));
        }
    }

    fn factor(&mut self) -> Result<Node, MathError> {
        if self.peek() == Some('-') {
            self.at += 1;
            return Ok(Node::Negate(Box::new(self.factor()?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Node, MathError> {
        let Some(first) = self.peek() else {
            return Err(self.end());
        };
        match first {
            '(' => {
                self.at += 1;
                let inner = self.expression()?;
                self.close()?;
                Ok(inner)
            }
            '"' => self.quoted(),
            c if c.is_ascii_digit() || c == '.' => self.number(),
            c if c.is_ascii_alphabetic() || c == '@' || c == '_' => self.name(),
            found => Err(MathError::UnexpectedCharacter {
                found,
                position: self.position(),
            }),
        }
    }

    /// A number with an optional exponent and SPICE suffix.
    fn number(&mut self) -> Result<Node, MathError> {
        let start = self.at;
        let invalid = MathError::InvalidNumber {
            position: start + 1,
        };
        let digit = |c: Option<&char>| c.is_some_and(char::is_ascii_digit);
        while digit(self.chars.get(self.at)) {
            self.at += 1;
        }
        if self.chars.get(self.at) == Some(&'.') {
            self.at += 1;
            while digit(self.chars.get(self.at)) {
                self.at += 1;
            }
        }
        if matches!(self.chars.get(self.at), Some('e' | 'E')) {
            let sign = usize::from(matches!(self.chars.get(self.at + 1), Some('+' | '-')));
            if digit(self.chars.get(self.at + 1 + sign)) {
                self.at += 1 + sign;
                while digit(self.chars.get(self.at)) {
                    self.at += 1;
                }
            }
        }
        while self
            .chars
            .get(self.at)
            .is_some_and(char::is_ascii_alphabetic)
        {
            self.at += 1;
        }
        // Nothing of a number may follow its suffix.
        if self
            .chars
            .get(self.at)
            .is_some_and(|&c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
        {
            return Err(invalid);
        }
        let text: String = self.chars[start..self.at].iter().collect();
        parse_spice_number(&text).map(Node::Number).ok_or(invalid)
    }

    /// A signal name in quotes, for names that cannot be written otherwise.
    fn quoted(&mut self) -> Result<Node, MathError> {
        let position = self.position();
        self.at += 1;
        let start = self.at;
        while self.chars.get(self.at).is_some_and(|&c| c != '"') {
            self.at += 1;
        }
        if self.at >= self.chars.len() {
            return Err(self.end());
        }
        let name = self.chars[start..self.at].iter().collect();
        self.at += 1;
        Ok(Node::Signal { name, position })
    }

    /// A signal such as `v(out)` or `m1#branch`, or the function `abs`.
    fn name(&mut self) -> Result<Node, MathError> {
        let start = self.at;
        while self
            .chars
            .get(self.at)
            .is_some_and(|&c| c.is_ascii_alphanumeric() || "_.#@[]".contains(c))
        {
            self.at += 1;
        }
        let name: String = self.chars[start..self.at].iter().collect();
        let opens = self.peek() == Some('(');
        if name.eq_ignore_ascii_case("abs") {
            if !opens {
                return Err(match self.peek() {
                    Some(found) => MathError::UnexpectedCharacter {
                        found,
                        position: self.position(),
                    },
                    None => self.end(),
                });
            }
            self.at += 1;
            let inner = self.expression()?;
            self.close()?;
            return Ok(Node::Abs(Box::new(inner)));
        }
        if !opens {
            return Ok(Node::Signal {
                name,
                position: start + 1,
            });
        }
        // The parentheses belong to the name, as in v(a,b).
        let open = self.at;
        let mut depth = 0usize;
        while let Some(&c) = self.chars.get(self.at) {
            self.at += 1;
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                let rest: String = self.chars[open..self.at].iter().collect();
                return Ok(Node::Signal {
                    name: name + &rest,
                    position: start + 1,
                });
            }
        }
        Err(MathError::MissingParenthesis {
            position: self.at + 1,
        })
    }
}

/// A name as it is compared: without spaces and without regard to case.
pub(super) fn normalized(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn find<'a>(plot: &'a PlotData, name: &str, position: usize) -> Result<&'a Vector, MathError> {
    let wanted = normalized(name);
    plot.vectors
        .iter()
        .find(|v| normalized(&v.name) == wanted)
        .ok_or_else(|| MathError::UnknownSignal {
            name: name.to_owned(),
            position,
        })
}

/// What is known of the unit of a part of an expression.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dimension {
    /// A number written in the expression.
    Number,
    /// Exponents of volt and ampere.
    Powers((i32, i32)),
    /// A signal in a unit that takes no part in products, or without one.
    Other(Unit),
    /// A combination whose unit is not known.
    Unknown,
}

impl Dimension {
    fn combine(self, operator: Operator, other: Dimension) -> Dimension {
        use Dimension::{Number, Powers, Unknown};
        match (operator, self, other) {
            (_, Number, Number) => Number,
            (Operator::Add | Operator::Subtract, Powers(a), Powers(b)) if a == b => Powers(a),
            (Operator::Add | Operator::Subtract, Powers(a), Number)
            | (Operator::Add | Operator::Subtract, Number, Powers(a)) => Powers(a),
            (Operator::Multiply | Operator::Divide, a, b) => {
                let powers = |d| match d {
                    Number => Some((0, 0)),
                    Powers(p) => Some(p),
                    _ => None,
                };
                let sign = if operator == Operator::Divide { -1 } else { 1 };
                match (powers(a), powers(b)) {
                    (Some(a), Some(b)) => Powers((a.0 + sign * b.0, a.1 + sign * b.1)),
                    _ => Unknown,
                }
            }
            _ => Unknown,
        }
    }

    fn unit(self) -> Unit {
        match self {
            Dimension::Powers(powers) => Unit::from_dimension(powers),
            Dimension::Other(unit) => unit,
            Dimension::Number | Dimension::Unknown => Unit::None,
        }
    }
}

fn dimension(node: &Node, plot: &PlotData) -> Result<Dimension, MathError> {
    Ok(match node {
        Node::Number(_) => Dimension::Number,
        Node::Signal { name, position } => {
            let unit = Unit::from(&find(plot, name, *position)?.quantity);
            match unit.dimension() {
                Some(powers) if unit != Unit::None => Dimension::Powers(powers),
                _ => Dimension::Other(unit),
            }
        }
        Node::Negate(inner) | Node::Abs(inner) => dimension(inner, plot)?,
        Node::Binary(operator, left, right) => {
            dimension(left, plot)?.combine(*operator, dimension(right, plot)?)
        }
    })
}

/// A kind of value that expressions are calculated in.
trait Number:
    Copy
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    fn constant(value: f64) -> Self;
    fn magnitude(self) -> Self;
    fn samples(data: &VectorData) -> Vec<Self>;
}

impl Number for f64 {
    fn constant(value: f64) -> Self {
        value
    }

    fn magnitude(self) -> Self {
        self.abs()
    }

    fn samples(data: &VectorData) -> Vec<Self> {
        data.real_parts()
    }
}

impl Number for Complex64 {
    fn constant(value: f64) -> Self {
        Complex64::new(value, 0.0)
    }

    fn magnitude(self) -> Self {
        Complex64::new(Complex64::abs(self), 0.0)
    }

    fn samples(data: &VectorData) -> Vec<Self> {
        match data {
            VectorData::Real(v) => v.iter().map(|&x| Complex64::new(x, 0.0)).collect(),
            VectorData::Complex(v) => v.clone(),
        }
    }
}

/// The value of a part of an expression: one for all samples, or one each.
enum Value<T> {
    Constant(T),
    Samples(Vec<T>),
}

fn value<T: Number>(node: &Node, plot: &PlotData) -> Result<Value<T>, MathError> {
    let each = |v: Value<T>, f: &dyn Fn(T) -> T| match v {
        Value::Constant(x) => Value::Constant(f(x)),
        Value::Samples(xs) => Value::Samples(xs.into_iter().map(f).collect()),
    };
    Ok(match node {
        Node::Number(n) => Value::Constant(T::constant(*n)),
        Node::Signal { name, position } => {
            Value::Samples(T::samples(&find(plot, name, *position)?.data))
        }
        Node::Negate(inner) => each(value(inner, plot)?, &|x| -x),
        Node::Abs(inner) => each(value(inner, plot)?, &T::magnitude),
        Node::Binary(operator, left, right) => {
            let apply: fn(T, T) -> T = match operator {
                Operator::Add => |a, b| a + b,
                Operator::Subtract => |a, b| a - b,
                Operator::Multiply => |a, b| a * b,
                Operator::Divide => |a, b| a / b,
            };
            match (value(left, plot)?, value(right, plot)?) {
                (Value::Constant(a), Value::Constant(b)) => Value::Constant(apply(a, b)),
                (Value::Samples(a), Value::Constant(b)) => {
                    Value::Samples(a.into_iter().map(|a| apply(a, b)).collect())
                }
                (Value::Constant(a), Value::Samples(b)) => {
                    Value::Samples(b.into_iter().map(|b| apply(a, b)).collect())
                }
                (Value::Samples(a), Value::Samples(b)) => {
                    Value::Samples(a.into_iter().zip(b).map(|(a, b)| apply(a, b)).collect())
                }
            }
        }
    })
}

fn is_complex(node: &Node, plot: &PlotData) -> Result<bool, MathError> {
    Ok(match node {
        Node::Number(_) => false,
        Node::Signal { name, position } => {
            matches!(find(plot, name, *position)?.data, VectorData::Complex(_))
        }
        Node::Negate(inner) | Node::Abs(inner) => is_complex(inner, plot)?,
        Node::Binary(_, left, right) => {
            // Both sides, so that every unknown signal is reported.
            let left = is_complex(left, plot)?;
            is_complex(right, plot)? || left
        }
    })
}

fn samples<T: Number>(node: &Node, plot: &PlotData) -> Result<Vec<T>, MathError> {
    Ok(match value(node, plot)? {
        Value::Constant(x) => vec![x; plot.scale.data.len()],
        Value::Samples(xs) => xs,
    })
}

impl Expression {
    /// Parses `text`.
    ///
    /// # Errors
    ///
    /// The first thing that is wrong with the text.
    pub fn parse(text: &str) -> Result<Self, MathError> {
        if text.trim().is_empty() {
            return Err(MathError::Empty);
        }
        let chars: Vec<char> = text.chars().collect();
        if chars.len() > MAX_LENGTH {
            return Err(MathError::TooLong);
        }
        let mut parser = Parser { chars, at: 0 };
        let root = parser.expression()?;
        match parser.peek() {
            None => Ok(Self { root }),
            Some(found) => Err(MathError::UnexpectedCharacter {
                found,
                position: parser.position(),
            }),
        }
    }

    /// The unit of the expression over the signals of `plot`, without calculating it.
    ///
    /// # Errors
    ///
    /// [`MathError::UnknownSignal`] when a signal is not among the results.
    pub fn unit(&self, plot: &PlotData) -> Result<Unit, MathError> {
        Ok(dimension(&self.root, plot)?.unit())
    }

    /// The values and unit of the expression over the signals of `plot`: complex for the signals
    /// of an AC analysis, real otherwise. A value that is not finite, such as a division by zero,
    /// is kept as it is.
    ///
    /// # Errors
    ///
    /// [`MathError::UnknownSignal`] when a signal is not among the results.
    pub fn evaluate(&self, plot: &PlotData) -> Result<(VectorData, Unit), MathError> {
        let unit = self.unit(plot)?;
        let complex = is_complex(&self.root, plot)? || plot.analysis.is_frequency_domain();
        let data = if complex {
            VectorData::Complex(samples(&self.root, plot)?)
        } else {
            VectorData::Real(samples(&self.root, plot)?)
        };
        Ok((data, unit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::AnalysisKind;
    use crate::sim::Quantity;

    fn real(name: &str, quantity: Quantity, data: &[f64]) -> Vector {
        Vector {
            name: name.into(),
            quantity,
            data: VectorData::Real(data.to_vec()),
        }
    }

    /// v(a) = 1, 2, 3; v(b) = 4, 0, -2; i(r1) = 0.5, 0.5, 0.5; temp (no unit) = 10, 20, 30;
    /// v(a,b), m1#branch, v(x y) and a name in odd characters.
    fn plot() -> PlotData {
        PlotData {
            name: "Transient Analysis".into(),
            analysis: AnalysisKind::Transient,
            scale: real("time", Quantity::Time, &[0.0, 1.0, 2.0]),
            vectors: vec![
                real("v(a)", Quantity::Voltage, &[1.0, 2.0, 3.0]),
                real("v(b)", Quantity::Voltage, &[4.0, 0.0, -2.0]),
                real("i(r1)", Quantity::Current, &[0.5, 0.5, 0.5]),
                real(
                    "temp",
                    Quantity::Other("temperature".into()),
                    &[10.0, 20.0, 30.0],
                ),
                real("v(a,b)", Quantity::Voltage, &[7.0, 7.0, 7.0]),
                real("m1#branch", Quantity::Current, &[2.0, 2.0, 2.0]),
                real("@r1[i]", Quantity::Current, &[3.0, 3.0, 3.0]),
                real("odd name-1", Quantity::Voltage, &[9.0, 9.0, 9.0]),
            ],
        }
    }

    fn values(text: &str) -> Vec<f64> {
        let (data, _) = Expression::parse(text)
            .unwrap_or_else(|e| panic!("{text}: {e}"))
            .evaluate(&plot())
            .unwrap_or_else(|e| panic!("{text}: {e}"));
        match data {
            VectorData::Real(v) => v,
            VectorData::Complex(_) => panic!("{text}: complex"),
        }
    }

    fn unit(text: &str) -> Unit {
        let expression = Expression::parse(text).unwrap();
        let of = expression.unit(&plot()).unwrap();
        assert_eq!(expression.evaluate(&plot()).unwrap().1, of, "{text}");
        of
    }

    #[test]
    fn precedence_and_signs() {
        assert_eq!(values("v(a) + v(b) * 2"), [9.0, 2.0, -1.0]);
        assert_eq!(values("(v(a) + v(b)) * 2"), [10.0, 4.0, 2.0]);
        assert_eq!(values("v(a) - 1 - 1"), [-1.0, 0.0, 1.0]);
        assert_eq!(values("12 / v(a) / 2"), [6.0, 3.0, 2.0]);
        assert_eq!(values("-v(a)"), [-1.0, -2.0, -3.0]);
        assert_eq!(values("2 * -v(a)"), [-2.0, -4.0, -6.0]);
        assert_eq!(values("--v(a)"), [1.0, 2.0, 3.0]);
        assert_eq!(values("abs(v(b) - 1)"), [3.0, 1.0, 3.0]);
        assert_eq!(values("ABS ( -2 )"), [2.0, 2.0, 2.0]);
    }

    #[test]
    fn numbers_with_spice_suffixes() {
        for (text, value) in [
            ("1k", 1e3),
            ("4.7u", 4.7e-6),
            ("2meg", 2e6),
            ("1e-3", 1e-3),
            ("2.5E+2", 250.0),
            (".5", 0.5),
            ("3V", 3.0),
        ] {
            assert_eq!(values(text), [value; 3], "{text}");
        }
        assert_eq!(values("1e3*v(a)"), [1000.0, 2000.0, 3000.0]);
    }

    #[test]
    fn signal_names() {
        assert_eq!(values("V(A)"), [1.0, 2.0, 3.0]);
        assert_eq!(values("v ( a )"), [1.0, 2.0, 3.0]);
        // One signal with a comma in its name, and two signals.
        assert_eq!(values("v(a, b)"), [7.0; 3]);
        assert_eq!(values("v(a)-v(b)"), [-3.0, 2.0, 5.0]);
        assert_eq!(values("m1#branch + @r1[i]"), [5.0; 3]);
        assert_eq!(values("temp"), [10.0, 20.0, 30.0]);
        assert_eq!(values("\"odd name-1\" + 1"), [10.0; 3]);
    }

    #[test]
    fn units_follow_the_expression() {
        assert_eq!(unit("v(a) - v(b)"), Unit::Volt);
        assert_eq!(unit("v(a) + 1"), Unit::Volt);
        assert_eq!(unit("1 - i(r1)"), Unit::Ampere);
        assert_eq!(unit("v(a) * i(r1)"), Unit::Watt);
        assert_eq!(unit("v(a) / i(r1)"), Unit::Ohm);
        assert_eq!(unit("i(r1) / v(a)"), Unit::Siemens);
        assert_eq!(unit("v(a) / v(b)"), Unit::None);
        assert_eq!(unit("-abs(v(a))"), Unit::Volt);
        assert_eq!(unit("2 * v(a)"), Unit::Volt);
        assert_eq!(unit("v(a) + i(r1)"), Unit::None);
        assert_eq!(unit("v(a) * v(b)"), Unit::None);
        assert_eq!(unit("temp"), Unit::None);
        assert_eq!(unit("temp * v(a)"), Unit::None);
        assert_eq!(unit("42"), Unit::None);
    }

    #[test]
    fn a_unit_that_is_not_known_stays_unknown_and_exact_ones_come_back() {
        // Not amperes: the product of two voltages is not a plain number.
        assert_eq!(unit("(v(a) * v(b)) * i(r1)"), Unit::None);
        // A ratio of voltages is a number.
        assert_eq!(unit("(v(a) / v(b)) * i(r1)"), Unit::Ampere);
        // Volts squared per volt are volts again.
        assert_eq!(unit("v(a) * v(b) / v(a)"), Unit::Volt);
        assert_eq!(unit("(v(a) + i(r1)) * i(r1)"), Unit::None);
        assert_eq!(unit("temp * v(a) / temp"), Unit::None);
    }

    #[test]
    fn division_by_zero_gives_values_that_are_not_finite() {
        let v = values("v(a) / v(b)");
        assert_eq!((v[0], v[2]), (0.25, -1.5));
        assert!(!v[1].is_finite());
        // Tiny divisors keep their accuracy.
        assert_eq!(values("1e-200 / 1e-200"), [1.0; 3]);
    }

    #[test]
    fn complex_values_of_an_ac_analysis() {
        let complex = |name: &str, data: &[(f64, f64)]| Vector {
            name: name.into(),
            quantity: Quantity::Voltage,
            data: VectorData::Complex(data.iter().map(|&(r, i)| Complex64::new(r, i)).collect()),
        };
        let ac = PlotData {
            name: "AC Analysis".into(),
            analysis: AnalysisKind::Ac,
            scale: real("frequency", Quantity::Frequency, &[1.0, 10.0]),
            vectors: vec![
                complex("v(a)", &[(1.0, 1.0), (0.0, 2.0)]),
                complex("v(b)", &[(1.0, 0.0), (0.0, 1.0)]),
            ],
        };
        let evaluate = |text: &str| match Expression::parse(text).unwrap().evaluate(&ac).unwrap() {
            (VectorData::Complex(v), unit) => (v, unit),
            _ => panic!("{text}: real"),
        };
        let (v, unit) = evaluate("v(a) / v(b)");
        assert_eq!(unit, Unit::None);
        assert_eq!(v, [Complex64::new(1.0, 1.0), Complex64::new(2.0, 0.0)]);
        let (v, unit) = evaluate("abs(v(a) - v(b)) * 2");
        assert_eq!(unit, Unit::Volt);
        assert_eq!(v, [Complex64::new(2.0, 0.0), Complex64::new(2.0, 0.0)]);
        // A constant alone is complex too, like every signal of the analysis.
        assert_eq!(evaluate("3").0, [Complex64::new(3.0, 0.0); 2]);
    }

    #[test]
    fn every_error_names_the_problem_and_its_place() {
        let error = |text: &str| Expression::parse(text).expect_err(text);
        assert_eq!(error(""), MathError::Empty);
        assert_eq!(error("   "), MathError::Empty);
        let unexpected = |found, position| MathError::UnexpectedCharacter { found, position };
        assert_eq!(error("v(a) $ 2"), unexpected('$', 6));
        assert_eq!(error("v(a))"), unexpected(')', 5));
        assert_eq!(error("* 2"), unexpected('*', 1));
        assert_eq!(error("1 2"), unexpected('2', 3));
        assert_eq!(error("µ"), unexpected('µ', 1));
        assert_eq!(error("v(a) +"), MathError::UnexpectedEnd { position: 7 });
        assert_eq!(error("-"), MathError::UnexpectedEnd { position: 2 });
        assert_eq!(error("\"v(a)"), MathError::UnexpectedEnd { position: 6 });
        assert_eq!(
            error("(v(a) + 1"),
            MathError::MissingParenthesis { position: 10 }
        );
        assert_eq!(error("v(a"), MathError::MissingParenthesis { position: 4 });
        assert_eq!(
            error("abs(1"),
            MathError::MissingParenthesis { position: 6 }
        );
        assert_eq!(
            error("(1 2)"),
            MathError::MissingParenthesis { position: 4 }
        );
        assert_eq!(error("abs 1"), unexpected('1', 5));
        for text in ["1.2.3", "2 + 1k5", "."] {
            assert!(
                matches!(error(text), MathError::InvalidNumber { .. }),
                "{text}"
            );
        }
        assert_eq!(error("2 + 1k5"), MathError::InvalidNumber { position: 5 });
        let unknown = Expression::parse("v(a) + v(zz)").unwrap();
        let expected = MathError::UnknownSignal {
            name: "v(zz)".into(),
            position: 8,
        };
        assert_eq!(unknown.unit(&plot()), Err(expected.clone()));
        assert_eq!(unknown.evaluate(&plot()).map(|_| ()), Err(expected));
        // The independent variable is not a signal.
        assert!(Expression::parse("time").unwrap().unit(&plot()).is_err());
    }

    #[test]
    fn an_unlabeled_node_is_named_with_what_it_needs() {
        let error = MathError::UnlabeledNode {
            name: "v(n001)".into(),
            position: 10,
        };
        assert_eq!(
            error.to_string(),
            "cannot use 'v(n001)' at position 10: the node needs a label"
        );
    }

    #[test]
    fn a_signal_inside_a_part_is_named_with_the_way_to_use_it() {
        let error = MathError::Inside {
            name: "i(e.x1.e1)".into(),
            position: 1,
        };
        assert_eq!(
            error.to_string(),
            "cannot use 'i(e.x1.e1)' at position 1: it is inside a subcircuit or device; copy it \
             in a script to use it"
        );
    }

    #[test]
    fn extreme_input_is_refused_without_overflowing_the_stack() {
        let deep = format!("{}1{}", "(".repeat(100_000), ")".repeat(100_000));
        assert_eq!(Expression::parse(&deep), Err(MathError::TooLong));
        let long = vec!["1"; 100_000].join("+");
        assert_eq!(Expression::parse(&long), Err(MathError::TooLong));
        assert!(Expression::parse(&"-".repeat(500)).is_err());
        assert!(Expression::parse(&format!("{}1", "-".repeat(500))).is_ok());
    }
}
