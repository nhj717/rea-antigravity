# Active Plan
Task-ID: 2026-11-20-gnome-calculator-arch

## Target Metadata
- Binary: `/usr/bin/gnome-calculator` (ELF64 x86-64 PIE, dynamically linked, stripped, 948,840 bytes, SHA-256 `5caa4711b124f2bb2bbaa4a5f5a2704892661b92f898fa3a6f259c909df7a1c4`)
- Stack: Vala-compiled C + GTK4 (`libgtk-4`), Libadwaita (`libadwaita-1`), GtkSourceView 5 (`libgtksourceview-5`), GLib/GIO, GNU MPFR/MPC (`libmpfr`, `libmpc`), libsoup-3.0 + libxml2; embedded GResource at `.gresource.gnome_calculator` (`0x83808`).
- Note: `rea` MCP deep-analysis providers (Ghidra/Hopper/IDA/Kuna/Rizin) are not configured locally; used `rea` MCP `open_binary` + `inspect_with_objdump` and bounded Linux CLI (`triage_binary.py`, `strings`, `readelf`, `objdump` via Python xref extraction).

## Ground-Truth Address/Symbol Map
- `gnome-calculator::0x15450` (`_start`) — ELF entry point; transfers control to `main` at `0x152f0`.
- `gnome-calculator::0x152f0` (`main`, `0x152f0..0x1544a`) — Initializes gettext/RNG, creates `Calculator` (`org.gnome.Calculator`), binds `/org/gnome/calculator` GResource, registers CLI options (`0xe2dc0`) via `g_application_add_main_option_entries`, calls `g_application_run`.
- `gnome-calculator::0xe2dc0` (`GOptionEntry[]` in `.data.rel.ro`) — CLI flags table: `--mode`/`-m`, `--solve`/`-s`, `--equation`/`-e`, `--version`/`-v`.
- `gnome-calculator::0x1e780` (`calculator_real_handle_local_options`, `0x1e780..0x1f037`) — Handles `--version` (`50.0`) and headless `--solve` by reading `org.gnome.calculator` GSettings (`angle-units`), evaluating via `Equation` (`lib/libcalculator.a.p/equation.c`), and printing result/error.
- `gnome-calculator::0x42180` (`parse_node_token`, `0x42180..0x421fe`) — `EquationParser` AST leaf helper (`lib/libcalculator.a.p/equation-parser.c`) validating single-token `ParseNode` entries.
- `gnome-calculator::0x441f0` (`parser_parse` / `parse_node_solve` hub, `0x441f0..0x452a1`) — Core expression parser & AST solver in `lib/libcalculator.a.p/equation-parser.c`; dispatches `ParseNode` evaluation (`rnode_solve_r`, `lr_node_solve_lr`) over `Number` (`libmpfr`/`libmpc`).
- `gnome-calculator::0x38a60` (`math_window_update_history` + inlined `history_view_insert_entry`/`history_entry_construct`, `0x38a60..0x38cfd`) — Builds `HistoryEntry` row with serialized equation/answer labels, wires `equation-clicked`/`answer-clicked` signals, and inserts into `HistoryView` `GtkListBox`.

## Next Anchors (Not Yet Inspected)
- `gnome-calculator::0x29fa0`, `0x2a300`, `0x5c760` — `MathEquation` solve-state callers (`math_equation_get_in_solve`, async/GUI solve thread & `SolveData`).
- `gnome-calculator::0x7e820` / `0x7eb20` string xrefs — `math_window_previous_in_history` and `history_view_clear` for history navigation/clearing.
- `lib/libcalculator.a.p/currency-provider.c` & `providers/*-provider.c` — Networked exchange-rate fetchers (`libsoup-3.0` + `libxml2`).
