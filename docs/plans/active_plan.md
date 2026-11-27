# Active Plan
Task-ID: 2026-11-25-hwpx-studio-quickfixes-and-parity-roadmap

## Tooling
- Rust workspace: `hwpx-studio/` (`crates/hwpx-core`, `crates/hwpx-cli`, `crates/hwpx-app`, `edition = "2021"`).
- Build/Test/Verify CLI: `cargo test --workspace`, `cargo build --release`, `target/release/hwpx-cli.exe sample sample.hwpx`, `target/release/hwpx-cli.exe inspect sample.hwpx`.

## Ground-Truth File Map
- `docs/plans/2026-11-25-hwpx-studio-full-parity-roadmap.md` — Full 4-track Hangul 2018 parity roadmap (Phases 4–7: Track A Chrome/Rulers/Status, Track B Dialogs/Menus, Track C Editing/Layout/Rich Tables, Track D Lossless HWPX/HWP5/PDF/Print).
- `hwpx-studio/crates/hwpx-core/src/{tools,convert,writer,reader,lib}.rs` — Quick fixes: PII mask styles & card/bank detection, cross-run UTF-8-safe replace, LCS diff, HTML embedded images/table spans/landscape, HWPX `BREAK_WORD`/pageNum/paper_tint/footnote/memo/hyperlink/col_weights/table preset round-trip.
- `hwpx-studio/crates/hwpx-app/src/{fonts,state,dialogs,ribbon,canvas,main}.rs` — Quick fixes: real `HANBatang`/`HANDotum` Regular+Bold loading & serif-bold preservation, `Ctrl+C/X/V` RichClipboard interception, `Alt+N/O/S/V/P`/`Ctrl+Q,I`/`Ctrl+F4`/`Insert`/cell-block `M`/`S` shortcuts, caret-aware style-preserving `append_text_to_selected_para`, `default_font`/`auto_correct_enabled`/`insert_mode` wiring, unclamped `f32` paper margins aligned to rulers, read-only `.hwpx` `배포용 저장`, dynamic window title.

## Phase Gate
- [x] Phase 3b: Quick-Fix Pass (all 15 confirmed defects resolved & unit-tested)
- [x] Planning: Full 4-Track Hangul 2018 Parity Roadmap (`docs/plans/2026-11-25-hwpx-studio-full-parity-roadmap.md`)
- [ ] Phase 4: Track A1–A3 (Flat Chrome, Full Rulers, Status Bar) + Track D1 (Native OWPML Shapes, Lists, Multi-Section)
- [ ] Phase 5: Track C1–C4 (Typing Undo, Rich Table Cells, Page-Split Pagination, True Footnotes/Memos, `CF_HTML` Clipboard)
- [ ] Phase 6: Track B1–B3 (Multi-Tab `Alt+L`/`Alt+T`/`F7`, Missing Dialogs, Full Tab Dropdowns & Settings Persistence)
- [ ] Phase 7: Track D2–D3 (Full HWP 5.0 Import, Native PDF Export & Print, ODF Password Encryption)

## Verification Checks
- `cargo test --workspace` in `hwpx-studio/` — all `hwpx-core` and `hwpx-app` unit tests pass with 0 warnings.
- `cargo build --release` in `hwpx-studio/` — 0 errors; `clipboard.rs <= 150L`, `pagination.rs <= 350L`, `table_view.rs <= 350L`, `text_engine.rs <= 350L`.
- `hwpx-cli sample sample.hwpx` + `hwpx-cli inspect sample.hwpx` — valid `application/hwp+zip`, `breakNonLatinWord="BREAK_WORD"`, `<hp:pageNum pos="BOTTOM_CENTER"`.
