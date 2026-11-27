# Active Plan
Task-ID: 2026-11-24-hwpx-studio-phase1-2-parity

## Tooling
- Rust workspace: `hwpx-studio/` (`crates/hwpx-core`, `crates/hwpx-cli`, `crates/hwpx-app`, `edition = "2021"`).
- Reference Oracle: `C:\Program Files (x86)\Hnc\Office 2018\HOffice100\Bin\Hwp.exe`, `HNCFilter100.dll` (via `rea` MCP).
- Build/Test CLI: `cargo test --workspace`, `cargo build --release`, `target/release/hwpx-cli.exe`.

## Ground-Truth File Map
- `docs/re/hwpx-studio/spec.md` — Track 1 (`hwpx-core`) & Track 2 (`hwpx-app`) architecture and HWPX XML contracts.
- `hwpx-studio/crates/hwpx-core/src/model.rs` — `Document`, `Alignment`, `Paragraph`, `CharStyle`, `TableCell`, `ImageBlock`, `TextBoxBlock`, `ShapeBlock`, `pt_to_hwpunit`.
- `hwpx-studio/crates/hwpx-core/src/writer.rs` — `build_package_parts`, `build_header_xml`, `build_section0_xml`, `write_table_xml`, `write_textbox_xml`, `write_image_xml`.
- `hwpx-studio/crates/hwpx-core/src/reader.rs` — `parse_header_xml`, `parse_section_xml`, `read_hwpx_bytes`.
- `hwpx-studio/crates/hwpx-core/src/lib.rs` — Core roundtrip & regression unit tests.
- `hwpx-studio/crates/hwpx-app/src/text_engine.rs` — **NEW (`<= 350` lines)**: Korean wrapping, 6-way galley layout, `장평` mesh scaling, inline `↵`.
- `hwpx-studio/crates/hwpx-app/src/{canvas,ribbon,dialogs,state,main}.rs` — Canvas editor, persistent formatting toolbar, 9-way cell align, sort, shortcuts.

## Phase Gate
- [x] Phase 1: Triage & Codebase Inspection (`hwpx-core` + `hwpx-app` + `spec_scratch.md`)
- [x] Phase 2: Architecture & OWPML Parity Spec (`docs/re/hwpx-studio/spec.md`)
- [x] Phase 3: Track 1 — `HNCFilter100.dll` RE + `hwpx-core` Model/Writer/Reader/Tests + `sample.hwpx`
- [x] Phase 4: Track 2 — `hwpx-app` `text_engine.rs` (`<= 350L`) + Canvas/Toolbar/Dialogs/State/Shortcuts
- [x] Phase 5: Verifier Gate — workspace tests, release build, `hwpx-cli inspect sample.hwpx`, zero regressions

## Active Execution Plan
- [x] Task 1 (Track 1a — OWPML Ground Truth): Verified empirically from real `Hwp.exe` captures (`orig_02_tab_edit.png`, `orig_14_char_shape.png`, `orig_10_table_align.png`) — `shadeColor="#FFFFFFFF"` (`COLORREF_NONE`), `#BBGGRR` `COLORREF` hex order in HWP 2018 OWPML 1.4 (`version.xml` round-trip aware), omit `<hh:strikeout>` when false, explicit `#FFFFFF` `<hc:fillBrush>` on `borderFill id="2"`, direct `HWPUNIT` `<hh:margin>` without `HwpUnitChar` wrapper, and `pt_to_hwpunit(0.0)==0` + signed `hc:intent`.
- [x] Task 2 (Track 1b — `hwpx-core`): Update `model.rs`, `writer.rs`, `reader.rs`, `lib.rs` for 6-way `Alignment`, `VertAlign`, `BlockAlign`, signed `pt_to_hwpunit_signed`, `pt_to_hwpunit(0.0)==0`, fixed colors/strikeout/`HwpUnitChar`/`borderFill id="2"`, cell/object alignment persistence, and unit tests.
- [x] Task 3 (Track 1c — `sample.hwpx`): Regenerate `hwpx-studio/sample.hwpx` via `hwpx-cli` and verify XML contents.
- [x] Task 4 (Track 2a — `text_engine.rs`): Extract `crates/hwpx-app/src/text_engine.rs` (`<= 350L`) implementing Korean syllable wrapping, indent-aware `Justify`, `Distribute`/`Divide`, `Margin::ZERO`, inline `↵`, empty-row cursor align, trailing-space strip, cohesive list prefix, and `장평` mesh X scaling.
- [x] Task 5 (Track 2b — `hwpx-app` UI): Wire `text_engine.rs` & true `PageNumberPos::TopCenter` in `canvas.rs`; persistent `서식 도구 상자`, 6-way `문단 정렬`, 9-way `내용 정렬`, `편집 -> 정렬` in `ribbon.rs`/`dialogs.rs`; multi-block `(start..=end)` selection & `Ctrl+Shift+{M,L,C,R,T,I}` in `state.rs`.

## Verification Checks
- `cargo test --workspace` in `hwpx-studio/` — all existing + new roundtrip/layout/sort/unit tests pass.
- `cargo build --release` in `hwpx-studio/` — 0 errors; `crates/hwpx-app/src/text_engine.rs` `<= 350` lines.
- `hwpx-cli inspect hwpx-studio/sample.hwpx` + XML check — valid `mimetype`, zero `#FFFFFFFF` `shadeColor`, zero bogus `value="100"` `HwpUnitChar` indent, strikeout disabled cleanly.
