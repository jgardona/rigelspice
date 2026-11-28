# Contract: Math Expressions

## Grammar

```text
expression = term { ("+" | "-") term }
term       = factor { ("*" | "/") factor }
factor     = "-" factor | primary
primary    = number | "abs" "(" expression ")" | signal | "(" expression ")"
number     = SPICE number, with optional suffix (1k, 4.7u, 2meg, 1e-3)
signal     = name [ "(" text with balanced parentheses ")" ]  |  '"' text '"'
name       = letter or "@" "_" , then letters, digits, "_" "." "#" "@" "[" "]"
```

- Spaces are ignored between tokens.
- Signal names match result vector names without regard to case. `v(a, b)` matches `v(a,b)`.
- Quotes name a signal that the unquoted form cannot express.
- `v(a) - v(b)` is two signals; `v(a,b)` is one signal if the result has it.

## Units

| Operation | Unit of the result |
|-----------|--------------------|
| `x + y`, `x − y`, same unit | that unit |
| `x ± number` | unit of `x` |
| `x ± y`, different units | none |
| `x · y`, `x / y` | combined exponents: V·A = W, V/A = Ω, A/V = S, V/V = none; otherwise none |
| `abs(x)`, `−x` | unit of `x` |
| result signal with another unit (dB, time) in an operation | none |

## Values

- Transient, DC and operating point: real arithmetic per sample.
- AC: complex arithmetic per sample; `abs` gives the magnitude as a real value. Display then shows
  magnitude in dB and phase, as for result signals.
- Division by zero yields a non-finite sample, shown as a gap.

## Errors

Shown to the user with the position in the text: empty expression, unexpected character,
unexpected end, missing parenthesis, invalid number, unknown signal, name already in use.
