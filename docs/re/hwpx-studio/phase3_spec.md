# hwpx-studio Phase 3 — Rich Editing, 2D Tables & Multi-Column Pagination Spec
Task-ID: 2026-11-25-hwpx-studio-phase3-editing-layout

> **Modularity Rule:** Every NEW module (`clipboard.rs` <= 150L, `pagination.rs` <= 350L, `table_view.rs` <= 350L) MUST stay strictly within cap. Existing `hwpx-core`/`hwpx-app` files receive localized edits only.

## Track 1: `hwpx-core` (`model.rs`, `writer.rs`, `reader.rs`, `lib.rs`)

### 1.1 Rich Paragraph Range Editing & `ParaShape` (`model.rs`)
- **`Paragraph` range helpers** (char-indexed over Unicode scalar values, calling `coalesce_runs()`):
  - `extract_runs_range(&self, start_char: usize, end_char: usize) -> Vec<Run>`: slices styled runs cleanly across `[start_char..end_char)`.
  - `delete_char_range(&mut self, start_char: usize, end_char: usize) -> Vec<Run>`: removes `[start_char..end_char)`, returns deleted runs, preserves surrounding run styles, keeps `>= 1` empty run if emptied.
  - `insert_runs_at(&mut self, char_idx: usize, inserted: &[Run])` and `insert_plain_at(&mut self, char_idx: usize, text: &str)`: inserts styled runs or plain text inheriting `style_at_char(char_idx)`.
- **`ParaShape` snapshot**:
  - `pub struct ParaShape` `{ pub alignment: Alignment, pub line_spacing_pct: u16, pub indent_level: u8, pub first_line_indent_pt: f32, pub right_indent_pt: f32, pub space_before_pt: f32, pub space_after_pt: f32, pub list_kind: ListKind }`.
  - `Paragraph::para_shape(&self) -> ParaShape` and `Paragraph::apply_para_shape(&mut self, s: &ParaShape)`.

### 1.2 Active-Cell Table Ops, `row_span` Merge & Per-Cell Colors (`model.rs`)
- Extend `TableCell` with `#[serde(default)]`: `pub bg_color: Option<String>`, `pub border_color: Option<String>`.
- Add `Table` methods:
  - `insert_row_above(&mut self, r: usize) -> bool`, `insert_row_below(&mut self, r: usize) -> bool`.
  - `delete_row_at(&mut self, r: usize) -> bool`: refuses if `rows.len() <= 1`; if a `row_span > 1` starts at `r`, shifts anchor down to `r + 1` with `row_span - 1` (unhiding `r + 1..` cols across `col_span`); if a `row_span` crosses `r` from above, decrements `row_span` cleanly so zero orphaned `hidden` cells remain.
  - `insert_col_left(&mut self, c: usize) -> bool`, `insert_col_right(&mut self, c: usize) -> bool` (updates `col_weights`, expands crossing `col_span` or inserts fresh cells).
  - `delete_col_at(&mut self, c: usize) -> bool`: refuses if `col_count() <= 1`; updates `col_weights` and shifts/shrinks crossing `col_span` cleanly.
  - `merge_rect(&mut self, r1: usize, c1: usize, r2: usize, c2: usize) -> bool`: normalizes bounds, rejects empty/out-of-bounds or partially-overlapping external spans, expands `row_span`/`col_span` on `(r_lo, c_lo)`, joins non-empty cell texts with `"\n"`, marks covered cells `hidden = true` (`col_span = 1, row_span = 1`).
  - `merge_down(&mut self, r: usize, c: usize) -> bool`: merges `(r, c)` with `(r + row_span, c)` via `merge_rect` when `col_span` matches.
  - Upgrade `split_cell(&mut self, r: usize, c: usize) -> bool`: restores all covered cells across `r..r+row_span` × `c..c+col_span` (`hidden = false, col_span = 1, row_span = 1`).

### 1.3 Dynamic `borderFill` Persistence (`writer.rs`, `reader.rs`, `lib.rs`)
- **`writer.rs`**: When `TableCell.bg_color.is_some() || TableCell.border_color.is_some()`, intern `(border_rgb, fill_rgb)` via `StyleRegistry::intern_box_border_fill` (defaults: `"#718096"` border, header preset or `"#FFFFFF"` fill) with HWP 2018 `#BBGGRR` encoding on write.
- **`reader.rs`**: Parse `<hh:borderFill id="...">` in `parse_header_xml` into `ParsedHeader::border_fills: HashMap<usize, (Option<String>, Option<String>)>` (`normalize_owpml_color` when `bgr_colors`); populate `TableCell.{bg_color, border_color}` from `borderFillIDRef` when `id >= 7` (ignoring static preset IDs `1..=6`).
- **`lib.rs`**: Unit tests for `Paragraph` range ops, `ParaShape`, `Table` row/col insert/delete, `merge_rect`/`merge_down`/`split_cell`, and `rowSpan`/`colSpan` + `bg_color`/`border_color` HWPX round-trip.

---

## Track 2: `hwpx-app` Modular Subsystems & Integration

### 2.1 `crates/hwpx-app/src/clipboard.rs` (`<= 150` lines, zero external crates)
- `RichClipboard` storing `last_runs: Option<(String, Vec<Run>)>`.
- Win32 `#[cfg(windows)]` `extern "system"` FFI (`user32`: `OpenClipboard`, `CloseClipboard`, `EmptyClipboard`, `GetClipboardData`, `SetClipboardData`, `IsClipboardFormatAvailable`; `kernel32`: `GlobalAlloc`, `GlobalLock`, `GlobalUnlock`, `GlobalFree`) with RAII `ClipboardGuard` & `GlobalLockGuard` using `CF_UNICODETEXT` (`13`) UTF-16LE + NUL termination.
- Non-Windows fallback storing `String` in-memory; helpers `copy_runs`, `copy_plain`, `paste_runs`, `has_text_or_runs`.

### 2.2 `crates/hwpx-app/src/pagination.rs` (`<= 350` lines)
- `pub struct PageLayout { pub columns: Vec<Vec<usize>> }` (`1..=3` columns per page).
- `paginate_document(doc: &Document, measured: &HashMap<usize, f32>, content_w: f32, page_body_h: f32, col_gap: f32, zoom: f32) -> Vec<PageLayout>`:
  - Computes `col_w = (content_w - col_gap * (cols - 1) as f32) / cols as f32`.
  - Uses `measured.get(&idx)` when present; otherwise deterministic fallback height estimate for `Paragraph` (wrapped char count / `col_w` * line height + spacing), `Table`, `Image`, `TextBox`, `Shape`, `HorizontalRule`.
  - Flows blocks in `NEWSPAPER` order: fills col `0..cols-1` up to `page_body_h` (always allowing >=1 block per empty column), advances to next page on overflow or `Block::PageBreak`.
  - Unit tests: multi-page overflow, `Block::PageBreak`, and 2단/3단 newspaper column balancing.

### 2.3 `crates/hwpx-app/src/table_view.rs` (`<= 350` lines)
- `TableSelection { anchor: (usize, usize), focus: (usize, usize) }` with `normalized_rect() -> (usize, usize, usize, usize)`.
- `draw_table_block(...)` computes exact `(col_x[0..C], col_w[0..C])` from `col_weights` and `(row_y[0..R], row_h[0..R])` (pre-measuring unspanned rows and distributing `row_span` height) so vertical `row_span` and horizontal `col_span` cells render in true spanning `Rect`s.
- Renders crisp Hangul borders (`border_color` or preset), per-cell `bg_color` / header shading, multi-cell selection tint (`Shift+Click` & `F5` + Arrow keys), active cell `TextEdit` (`9`-way `alignment` + `vert_align`), `Tab`/`Shift+Tab` next/prev visible cell navigation, and draggable column dividers.

### 2.4 Integration (`state.rs`, `canvas.rs`, `ribbon.rs`, `dialogs.rs`, `main.rs`)
- **`state.rs`**: Add `rich_clipboard: RichClipboard`, `copied_para_shape: Option<ParaShape>`, `format_painter_armed: bool`, `format_painter_mode: FormatPainterMode` (`CharOnly`, `ParaOnly`, `Both`), `table_selection: Option<(usize, usize, usize, usize, usize)>`, and `block_heights: HashMap<usize, f32>` on `DocumentTab`. Wire Cut/Copy/Paste to `active_char_selection()` + `rich_clipboard` across paragraphs/cells/textboxes/shapes, falling back to `clipboard_block` only on non-text objects with no text selection.
- **`dialogs.rs` & `ribbon.rs`**:
  - Keep Ribbon `붙이기` enabled whenever `rich_clipboard.has_content()` or `clipboard_block.is_some()`.
  - Add compact `모양 복사 (Alt+C)` dialog (`CharOnly`, `ParaOnly`, `Both`), arming format painter; wire one-click apply on target paragraph/selection and `편집`/`서식` `모양 복사`/`모양 적용` buttons (`Alt+C`).
  - Upgrade `표` tab: `위에 줄 추가`, `아래에 줄 추가`, `줄 지우기`, `왼쪽에 칸 추가`, `오른쪽에 칸 추가`, `칸 지우기` (at active cell), `셀 합치기 (M)` (`merge_rect` if multi-cell selection else right/down), `아래 셀과 합치기`, `셀 나누기 (S)`, `셀 배경색` & `셀 테두리색` swatch pickers.
- **`canvas.rs` & `main.rs`**: Register `mod clipboard; mod pagination; mod table_view;` in `main.rs`. Replace `split_blocks_into_pages` with `pagination::paginate_document`, record `block_heights`, render `1..=3` columns side-by-side (`ui.columns` / explicit rects) with vertical column divider lines (removing `"[다단: N단 설정됨]"`), and delegate `Block::Table` to `table_view::draw_table_block`.
