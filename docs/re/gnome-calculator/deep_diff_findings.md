# Deep Differential Findings: Rust clone vs /usr/bin/gnome-calculator 50.0

Harness: `reconstructed/gnome-calculator/deep_diff.py [seed] [n_random]` (run via `python3`).
It generates every function × boundary/complex/negative inputs, operator × operand grids, syntax edge cases and random expression trees, then compares stdout, stderr and exit code against the original (UTF-8 locale, `LC_NUMERIC=C`).

**Result (seed 1): 2572 / 3329 match, 757 mismatches.** The earlier 314/314 suites only covered "happy-path" inputs.

## 1. Numeric bugs in the clone (real defects)
| Case | Original | Clone | Cause |
|---|---|---|---|
| `cos(e)`, `(0.001)!`, `0.99999999949`, `1.9999999995` | `0.998874793`, `0.999423772`, `0.999999999`, `1.999999999` | last digit off / rounds up | Serializer double-rounds: exponent is probed from a 2-digit rounded string. Needs one correct rounding (probe exponent with round-toward-zero). |
| `arg(-1)`, `arg(-2.5)` | `180` | `−180` | Negative real has imaginary `−0`; original returns `+π`. |
| `sqrt(-2)`, `sqrt(-0.5)`, `(-2)^0.5` | `−1.414213562i` | `+1.414…i` | Original takes the `pow` branch (`−i` for non-exact roots; exact squares such as `sqrt(-4)=2i` stay `+`). |
| `sinh(-(i)*(pi*100))` | `6.542553439i×10⁻³⁰⁰` | `6.542553439×10⁻³⁰⁰i` | Complex scientific format: `i` goes before `×10ⁿ`. |
| `twos(0)` | `4294967296` | `0` | Two's complement of 0 is 2^wordsize. |
| `stdev/var/varp/stdevp(i;1)` | real results (`1`, `0.5`, `0.707…`) | complex results | Original uses magnitudes for complex samples. |
| `10%^2`, `100+10%+10%` | `1`, `110.11` | `0.01`, `121` | Percent binds as postfix on the whole term differently. |
| `1 .5`, `2²⁻¹`, `sin⁻²(1)`, `sin⁻¹²(1)` | `1.5`, `1`, `8100`, `2.8×10²³` | `0.5`, `0.25`, … | Digit grouping across space+dot; multi-digit/negative superscript exponent on functions. |

## 2. Word-size / shift semantics (≈ 77 cases)
Original shifts are signed and word-size modular: `-1≪1 = −2`, `-3≫1 = −2`, `1≪-1 = 2147483648`, `1≪32 = 1`, `1≪63 = 2147483648`, `256≫32 = 256`, `1≫-1 = 0`.
Clone zeroes out / treats negatives as unsigned, and its error text differs (`Shift is only possible on integers` vs clone `…integer values`; non-integer shift *count* must also error).

## 3. Error-message gaps (≈ 330 cases)
The original returns specific messages that the clone replaces with `ErrorCode.INVALID` or another text:
- Arity: `Function “sin” takes 1 argument`, `… is missing arguments`, `takes 2 arguments`, `takes 3 arguments` (modexp), `takes 1 or 2 arguments` (`log`), `takes at least 2 arguments`; `log(8;2)=3` (two-arg log) is also unsupported; `gcd(1)=1`.
- Domain: `Combination/Permutation is only defined for non-negative integers`, `…undefined if n is less than r` (clone returns 0), `Greatest common divisor / Least common multiple is only defined for integers`, `Floor/Ceiling/Round is only defined for real numbers`, `Minimum/Maximum value / Median is only defined for real numbers`, `Modulus division is only defined for real numbers`, `Two’s complement is only defined for non-negative integers`, `Swap endianness is only possible on integers`, `Inverse tangent is undefined for values i and -i` (clone prints `0.@INF@i`), `The zeroth root of a number is undefined`, `Logarithm with base 0 or 1 is undefined`, `Need an integer to factorize`.
- `bswap(-1)` succeeds in the original (`−1`).

## 4. Lexer / parser structure (≈ 150 cases)
- `0 or 0`, `0 xor 0`, `0 xnor 0` → `UNKNOWN_VARIABLE`: after a lone `0`, whitespace then `o/x/b` is read as a radix prefix (`0 o 0 = 0`, `0 x 1 = 1`). `0xFF and 0x0F` fails the same way (space-separated hex digits swallow `a`).
- `0b102`, `++1`, `+-1`, `1 in 2`, `IN`, `1 IN 2` → `INVALID` in the original (clone accepts or says `UNKNOWN_VARIABLE`).
- Implicit multiplication is restricted in the original: `2i100`, `10²2`, `(1.5-2)log2(10)²`, `(2i3%)*pi`, `-2%1.5` are `INVALID`; `ee`, `ππ`, `ii` are accepted (clone: `UNKNOWN_VARIABLE`).
- Subscript base validation: `2₂`, `8₈`, `1₀`, `1₁`, `1₃₇` → `INVALID` (clone accepts or **panics** with exit 101 on radix 0/1/37; `c₁`, `C₀`, `a₀` also panic). `1F₁₆` = 31 (clone 15).
- `0^i` prints nothing in the original (exit 0).
- `1°C in K` / `1 K in °C` → `UNKNOWN_VARIABLE`; clone says `UNKNOWN_CONVERSION`.
- `f(x)` / `f(1)` with a function defined earlier in the same process: not applicable headless.

## 5. Error precedence (≈ 120 random-fuzz cases)
The original validates/resolves identifiers while parsing, **before** evaluating anything, so an `UNKNOWN_VARIABLE` / `UNKNOWN_FUNCTION` / `INVALID` anywhere in the expression wins over earlier arithmetic errors (`Bitwise … only defined…`, `Inverse sine is undefined…`, `Logarithm of zero…`). The clone evaluates left-to-right and reports the first error it hits.

## Method note
All findings come from black-box probing plus the binary's string table (error messages at `0x79c19–0x7a808`). Upstream source was **not** consulted.
