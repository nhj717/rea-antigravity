# hwpx-studio Phase 1–2 Hangul 2018 Parity Specification
Task-ID: 2026-11-24-hwpx-studio-phase1-2-parity

> **Line-Cap Rule:** Pre-existing `hwpx-studio` files (`model.rs`, `writer.rs`, `reader.rs`, `canvas.rs`, `ribbon.rs`, `dialogs.rs`, `state.rs`) already exceed 350 lines; keep edits minimal and localized. Any newly extracted submodule (specifically `crates/hwpx-app/src/text_engine.rs`) MUST remain `<= 350` lines.

## Track 1: `hwpx-core` Data Model & HWP 2018 OWPML Fidelity

### 1.1 Empirically Verified HWP 2018 OWPML 1.4 Ground Truth (`Hwp.exe` Oracle)
Verified against real `Hwp.exe` 2018 renders (`orig_02_tab_edit.png`, `orig_14_char_shape.png`, `orig_10_table_align.png`):
- **`shadeColor` (`<hh:charPr>`)**: Keep `shadeColor="#FFFFFFFF"` (`COLORREF_NONE`) when `highlight_color.is_none()` (`shadeColor="none"` renders solid black `음영 색` in HWP 2018; `reader.rs` filters `"none"`, `"#ffffffff"`, `"4294967295"`, and `"-1"` as `None`).
- **`COLORREF` `#BBGGRR` Hex Order + `version.xml` Round-Trip**: HWP 2018 OWPML 1.4 parses 6-digit `#XXXXXX` in `header.xml` as Win32 `COLORREF` `#BBGGRR` (`#1B4F72` -> `RGB(114,79,27)` brown, `#2B7CD3` -> orange, `#FEF08A` -> cyan, `#E8F1FC` -> peach). `writer.rs` converts 6-digit `#RRGGBB` via `rgb_to_owpml_bgr_hex` and stamps `xmlVersion="1.4"` + `application="YachaeHangul-HWP2018"` in `version.xml`; `reader.rs` detects the HWP 2018 BGR marker in `version.xml` (`YachaeHangul-HWP2018`, or `Hancom` with `major="5" minor="0"` / `xmlVersion="1.4"`) and swaps `#BBGGRR` back to `#RRGGBB` while preserving `#RRGGBB` for standard external HWPX files.
- **`<hh:strikeout>`**: Omit `<hh:strikeout .../>` completely when `!st.strikethrough` (matching `<hh:bold/>` and `<hh:italic/>`), emitting `<hh:strikeout shape="SOLID" color="{bgr_color}"/>` only when `st.strikethrough == true` (`<hh:strikeout shape="NONE"/>` forced strikethrough ON in HWP 2018).
- **`<hh:borderFill id="2">` (Table Body Cells)**: Emit explicit `<hc:fillBrush><hc:winBrush faceColor="#FFFFFF" hatchColor="#999999" alpha="0"/></hc:fillBrush>` so table body cells render crisp white rather than black in HWP 2018.
- **`<hh:paraPr>` Margins & `pt_to_hwpunit`**: Fix `pt_to_hwpunit(0.0) == 0` (`.max(0.0)` instead of `.max(100.0)` which produced bogus `value="100"` = 2-char indent under `HwpUnitChar`), clamp font `height` `.max(100)` in `CharStyle::key()` and `writer.rs`, add signed `pt_to_hwpunit_signed` / `hwpunit_to_pt_signed` for negative `내어쓰기` (`hc:intent`) + `right_indent_pt` (`hc:right`), and remove the `<hp:switch>/<hp:case HwpUnitChar>` wrapper.

### 1.2 `crates/hwpx-core/src/model.rs`
- `pt_to_hwpunit(pt: f32) -> u32`: change `.max(100.0)` to `.max(0.0)` so `pt_to_hwpunit(0.0) == 0`; update `CharStyle::key()` font height to `.max(100)`. Add `pt_to_hwpunit_signed(pt: f32) -> i32` and `hwpunit_to_pt_signed(units: i32) -> f32`.
- `Alignment`: add `Distribute` (`"DISTRIBUTE"`, `"배분 정렬"`) and `Divide` (`"DISTRIBUTE_SPACE"`, `"나눔 정렬"`). Update `as_hwpx()`, `from_hwpx()`, `label()`.
- New enums:
  - `VertAlign::{Top, Middle, Bottom}` (`as_hwpx` -> `"TOP" | "CENTER" | "BOTTOM"`, `from_hwpx`, `label` -> `"위" | "가운데" | "아래"`).
  - `BlockAlign::{Left, Center, Right}` (`as_hwpx` -> `"LEFT" | "CENTER" | "RIGHT"`, `from_hwpx`, `label`).
- Struct extensions (with `#[serde(default)]` for backwards compatibility):
  - `Paragraph`: add `right_indent_pt: f32` (default `0.0`); allow negative `first_line_indent_pt` (`내어쓰기`).
  - `TableCell`: add `alignment: Alignment` (default `Alignment::Left`), `vert_align: VertAlign` (default `VertAlign::Middle`).
  - `ImageBlock`: add `alignment: BlockAlign` (default `BlockAlign::Center`).
  - `TextBoxBlock`: add `alignment: Alignment` (default `Alignment::Left`).
  - `ShapeBlock`: add `alignment: BlockAlign` (default `BlockAlign::Center`), `text_alignment: Alignment` (default `Alignment::Center`).
- `Document::sort_blocks(&mut self, range: std::ops::RangeInclusive<usize>, ascending: bool) -> usize` (or sort helper for selected paragraphs/table rows in `가나다` Korean lexicographical order).

### 1.3 `crates/hwpx-core/src/writer.rs` & `reader.rs`
- **CharPr (`writer.rs` / `reader.rs`)**: keep `shadeColor="#FFFFFFFF"` (`COLORREF_NONE`) when `highlight_color.is_none()` (and accept both `"none"` and `"#FFFFFFFF"` in `reader.rs`); omit `<hh:strikeout .../>` completely when `!st.strikethrough`; convert 6-digit `#RRGGBB` <-> `#BBGGRR` symmetrically via `version.xml` marker.
- **ParaPr (`writer.rs` / `reader.rs`)**: remove `<hp:switch>/<hp:case HwpUnitChar>` wrapper; emit `<hh:margin>` directly in `HWPUNIT` with signed `first_indent_hu: i32` (`hc:intent`), `left_hu`, `right_indent_hu` (`hc:right`), `space_before_hu`, `space_after_hu`; round-trip in `parse_header_xml`.
- **BorderFills (`writer.rs`)**: add `<hc:fillBrush><hc:winBrush faceColor="#FFFFFF" hatchColor="#999999" alpha="0"/></hc:fillBrush>` on `borderFill id="2"` and convert `#RRGGBB` border/face colors to `#BBGGRR`.
- **Objects & Tables (`writer.rs` / `reader.rs`)**: persist `TableCell.alignment` via `intern_para` & `TableCell.vert_align` via `<hp:subList vertAlign="...">`; persist `ImageBlock.alignment`, `TextBoxBlock.alignment`, `ShapeBlock.alignment`/`text_alignment` via wrapper `<hp:p paraPrIDRef=...>` and `<hp:pos horzAlign=...>`.
- Regenerate `hwpx-studio/sample.hwpx` via `hwpx-cli sample sample.hwpx` after Track 1 tests pass.

---

## Track 2: `hwpx-app` Typography Engine, Persistent Toolbar & Shortcuts

### 2.1 `crates/hwpx-app/src/text_engine.rs` (`<= 350` lines, new module)
- **Korean Syllable Wrapping**: pre-process / configure `LayoutJob` wrap rules for `한글 단위: 글자` (allow line break between Hangul syllables/CJK chars) and `영어 단위: 단어` (keep ASCII words together until space/hyphen, break only if word > `max_w`).
- **6-Way Galley Alignment (`layout_paragraph_galley`)**:
  - Account for `first_line_indent_px` (positive 들여쓰기 and negative `내어쓰기` hanging offset), `indent_px`, and `right_indent_px`.
  - Strip trailing spaces on wrapped `Center` and `Right` rows before computing `dx` so centering/right-edge is pixel-true.
  - `Justify`: distribute inter-word space on non-final, non-newline rows even when `first_line_indent_pt != 0` or `right_indent_pt != 0`.
  - `Distribute` (`배분 정렬`): distribute total remaining width evenly across all inter-glyph gaps on **every** row (including last row).
  - `Divide` (`나눔 정렬`): distribute total remaining width evenly across inter-word space gaps on **every** row (including last row; fallback to inter-glyph if single word).
  - **Empty-row cursor**: adjust empty `Galley` row `rect` (`Center` -> `max_w * 0.5`, `Right` -> `max_w`) so blinking caret aligns with paragraph alignment.
  - **Real `장평` (`char_ratio` 50..=200%)**: scale glyph positions and `row.visuals.mesh` vertex X coordinates around each run/row origin by `char_ratio as f32 / 100.0` (updating `glyph.pos`, `glyph.size.x`, `row.rect`, and `mesh_bounds` so hit-testing & caret match visual width!).
- **Zero Width-Theft `↵` & Cohesive List Prefix**:
  - Configure `egui::TextEdit::multiline(...).margin(egui::Margin::ZERO)` (no inner padding theft).
  - Remove the 28px right column reserved for `↵`; paint `↵` inline right after the last glyph's end X on the final row of the `Galley` (using `show_para_marks`).
  - Render `list_prefix` / `Quote` bar cohesively inside the paragraph's aligned/indented flow so prefix never drifts from aligned text.
- **True `PageNumberPos::TopCenter`**: in `canvas.rs`, paint/center `- {page_num} -` horizontally across full `content_w` (independent of `header_text`).

### 2.2 State, Multi-Block Selection, Toolbar & Shortcuts (`state.rs`, `ribbon.rs`, `dialogs.rs`, `canvas.rs`)
- **`state.rs`**:
  - Add `block_selection: Option<(usize, usize)>` (normalized `start_block..=end_block`), Shift+Click / Shift+Up/Down block range selection, and `selected_block_range()`.
  - Extend `set_selected_alignment`, `apply_char_format`, and `active_para_style` to operate on `Paragraph` (and multi-block range), active `TableCell`, `TextBox`, `Shape`, and `Image`.
  - Add `sort_selected_blocks(ascending: bool)` (가나다 오름차순/내림차순).
- **`ribbon.rs` & `dialogs.rs`**:
  - `draw_quick_format_bar`: keep `서식 도구 상자` active for `Paragraph`, `Table` cell, `TextBox`, `Shape`, and `Image` (show 6-way align buttons; disable inapplicable controls cleanly rather than hiding the whole toolbar).
  - `서식` tab: add 6-way `문단 정렬` split/menu (`양쪽/왼쪽/가운데/오른쪽/배분/나눔`).
  - `표` tab: add 9-way `내용 정렬` grid (`Left/Center/Right` × `Top/Middle/Bottom` -> `TableCell.alignment` + `vert_align`).
  - `편집` tab: add `정렬` (`가나다 오름차순 / 내림차순` Data Sort).
  - `Alt+T` (`draw_para_shape_dialog`): support 6-way `Alignment`, negative `first_line_indent_pt` (`내어쓰기`), and `right_indent_pt`.
- **Shortcuts (`state.rs` / `canvas.rs`)**: bind `Ctrl+Shift+{M,L,C,R,T,I}` to `Justify`, `Left`, `Center`, `Right`, `Distribute`, `Divide` respectively.
