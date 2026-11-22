# Parity Audit: Rust MPFR/MPC Clone vs /usr/bin/gnome-calculator 50.0

## Differential Test Results (314 / 314 Expressions Matched)
- `parity_test.py` (basic, advanced, programming, financial, conversion, misc): **219 / 219 match** (stdout, stderr, exit code).
- Extended suite (statistics, 19 math/physics constants, bitwise shifts `≪`/`≫`, inverse/squared trig, additive percent, negative roots, domain errors): **55 / 55 match**.
- Edge suite (DMS `30°15'20"` & `sin(30°15′)`, complex trig `sin(i)`/`sin(30+i)`/`asin(2i)`/`atan(2i)`, variadic arbitrary-precision `gcd`/`lcm`, `modexp`, `1.5 and 3`): **40 / 40 match**.
- `diff_test.py`: **10 / 10 match** under both host locale (`LC_NUMERIC=de_DE.UTF-8`) and `LC_ALL=C`.

## Closed Gaps
- **Engine (`reconstructed/gnome-calculator/src/`):**
  - 1000-bit MPFR/MPC FFI (`libmpfr.so.6`, `libmpc.so.3`) + live GSettings `angle-units` in `--solve` via `libgio-2.0.so.0` FFI.
  - DMS angle parsing (`30°15'20"`, `30°15′20″`), radian-only complex trig, variadic arbitrary-precision `gcd`/`lcm`/`modexp`/`factorize`, and exact lexer/error parity (`1.5 and 3`).
- **GUI (`reconstructed/gnome-calculator/gui.py` + `providers.py`):**
  - Real GNOME `Gio.Settings("org.gnome.calculator")` integration + disk persistence of custom variables & functions (`~/.local/share/gnome-calculator-clone/`).
  - Syntax-highlighted `ExpressionDisplay` (`Gtk.TextView` + `Gtk.TextTag`) with live auto-completion popover (`Tab` to accept, configurable via `enabled-completions`).
  - All 4 currency providers (ECB, IMF, Bank of Canada, UN Treasury) + cached rates, refresh interval, currency display format (`code`/`name`/`both`), and Favorite Currencies.
  - Inline `MathConverter` bar in Conversion & Financial modes with live preview, all 10 Financial modal dialogs, 64-bit interactive toggle-bit grid + `á` Character-Code dialog in Programming mode, Light/Dark/High-Contrast styling (`Adw.StyleManager`), `gettext` catalog loading, and GNOME Help (`F1` → `yelp help:gnome-calculator`).
