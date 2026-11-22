# Behavioral Contract: `gnome-calculator --solve`

Source: Live probes of `/usr/bin/gnome-calculator` (v50.0, SHA-256 `5caa4711b124...`) + [2026-11-20-gnome-calculator-arch.md](../../plans/2026-11-20-gnome-calculator-arch.md).

## CLI Interface (`0x152f0`, `0xe2dc0`, `0x1e780`)
- `-s <expr>` / `--solve <expr>` / `--solve=<expr>`: Evaluates `<expr>` headlessly without launching GTK4 UI.
  - **Success:** Writes formatted result + `\n` to `stdout`, nothing to `stderr`, exits `0`.
  - **Failure:** Writes nothing to `stdout`, writes `Error: <message>\n` to `stderr`, exits `1`.
- `-v` / `--version`: Writes `gnome-calculator 50.0\n` to `stderr`, exits `0`.

## Evaluation Semantics (`0x441f0`, `libmpfr`/`libmpc`)
- **Precedence (low → high):**
  1. Additive: `+`, `-` (left-associative)
  2. Multiplicative: `*`, `/` (left-associative)
  3. Unary prefix: `+`, `-`
  4. Exponentiation: `^` (right-associative)
  5. Postfix: `!` (factorial), `%` (divide by 100)
  6. Primary: numbers, constants (`pi`, `e`), `func(arg)`, `(expr)`
- **Functions & Units:** `sqrt`, `abs`, `log` (base-10), `ln` (base-e), `sin`/`cos`/`tan` (degrees by default via `org.gnome.calculator` `angle-units`).
- **Formatting:**
  - Up to 9 fractional digits (rounded, trailing zeros stripped; `1/3` → `0.333333333`).
  - Negative results use Unicode minus `−` (`U+2212`), never ASCII `-`.
  - Decimal separator follows `LC_ALL` / `LC_NUMERIC` / `LANG` (`,` under `LC_NUMERIC=de_DE.UTF-8`, `.` under `LC_ALL=C`).

## Observed 10-Case Differential Matrix
| # | Expression | Exit | `stdout` (host `LC_NUMERIC=de_DE.UTF-8`) | `stderr` |
|---|---|---|---|---|
| 1 | `2+2` | `0` | `4\n` | `` |
| 2 | `10-3*2` | `0` | `4\n` | `` |
| 3 | `(10-3)*2` | `0` | `14\n` | `` |
| 4 | `-5+3` | `0` | `−2\n` | `` |
| 5 | `7/2` | `0` | `3,5\n` | `` |
| 6 | `2^10` | `0` | `1024\n` | `` |
| 7 | `5!` | `0` | `120\n` | `` |
| 8 | `sqrt(16) + sin(0)` | `0` | `4\n` | `` |
| 9 | `1/0` | `1` | `` | `Error: Division by zero is undefined\n` |
| 10 | `2+*3` | `1` | `` | `Error: ErrorCode.INVALID\n` (+ GLib critical) |
