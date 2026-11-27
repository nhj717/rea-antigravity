# Spec Scratch — hwpx-studio Phase 3 Editing, Table & Layout
Task-ID: 2026-11-25-hwpx-studio-phase3-editing-layout

## Subsystem Hypotheses & Data Structures
- **Rich Text & ParaShape (`hwpx-core/src/model.rs`)**: Range slicing (`extract_runs_range`, `delete_char_range`, `insert_runs_at`, `insert_plain_at`) preserves inline `Run` styles across clipboard cut/copy/paste; `ParaShape` snapshots all paragraph layout fields for real `Alt+C` `모양 복사`.
- **2D Table Ops & Cell Styling (`model.rs`, `writer.rs`, `reader.rs`)**: `TableCell` adds `bg_color`/`border_color`; `Table` gains active-cell row/col insert/delete, `merge_rect` (`R×C` incl. vertical `row_span`), `merge_down`, and 2D `split_cell`. Dynamic `hh:borderFill` IDs (`>= 7`) persist per-cell colors via `#BBGGRR` `COLORREF` round-trip.
- **Native Clipboard (`hwpx-app/src/clipboard.rs` <= 150L)**: Zero-crate Win32 `CF_UNICODETEXT` FFI (`user32`/`kernel32` with RAII `GlobalLock`/`CloseClipboard` guards) + `RichClipboard` storing `(plain_text, Vec<Run>)`.
- **Flow Pagination & Multi-Column (`hwpx-app/src/pagination.rs` <= 350L)**: Two-pass layout using `DocumentTab::block_heights` (`HashMap<usize, f32>`) + deterministic fallback estimates flows blocks across `1..=3` `NEWSPAPER` columns and pages while honoring `Block::PageBreak`.
- **2D Table Canvas (`hwpx-app/src/table_view.rs` <= 350L)**: Computes `(row_y, row_h, col_x, col_w)` grid so `row_span`/`col_span` cells occupy exact spanning `Rect`s with per-cell fills/borders, `Shift+Click`/`F5` multi-cell selection, `Tab` nav, and column drag.

## Key Anchor Findings
- `model.rs:1001,1448`: `Paragraph` & `Table` currently only support `merge_right`, col-only `split_cell`, and `remove_last_{row,col}`.
- `writer.rs:67,513,1089`: `StyleRegistry::extra_border_fills` (starting `id="7"`) already exists for boxes and can intern table cell `(border_rgb, fill_rgb)`.
- `canvas.rs:217,349`: Currently splits only on `Block::PageBreak` (`split_blocks_into_pages`) and renders `"[다단: N단 설정됨]"` placeholder.
- `state.rs:193`: `YachaeApp` currently only has `clipboard_block: Option<Block>` and `copied_style: Option<CharStyle>`.

## Open Questions
- Ensure `delete_row_at` / `delete_col_at` split or shrink crossing spans cleanly without leaving orphaned `hidden == true` cells.
- Handle `egui::ScrollArea` viewport stability when `block_heights` converges between frame 1 estimates and frame 2 measurements.
