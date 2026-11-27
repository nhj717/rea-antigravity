# hwpx-studio Full Hangul 2018 Parity Roadmap
Date: 2026-11-25  
Baseline: Post-Phase 3 + Quick-Fix Pass (15 defects resolved; `cargo test --workspace` & `cargo build --release` green)  
Reference Oracle: Hancom Hangul 2018 (`Hwp.exe`) + `hwpx-studio/docs/reference_screenshots_hwp2018/`

> **Modularity Rule**: Pre-existing large files (`ribbon.rs`, `dialogs.rs`, `canvas.rs`, `state.rs`, `model.rs`, `writer.rs`, `reader.rs`) receive localized glue edits only. All new subsystems MUST be extracted into focused submodules capped at `<= 350` lines each.

---

## Execution Order & Track Dependencies

```
Track D (Data Model & HWPX/HWP5 Format) ──┐
                                          ├──► Track B (Core Dialogs & Ribbon Completeness)
Track C (Editing, Layout & Table Engine) ─┘          │
                                                     ▼
                                            Track A (Visual/Chrome Polish & Screenshot Parity Gate)
```

- **Recommended Sequence**: **Phase 4 (Track D Core Schema + Track A Shell/Ruler/Status Quick Polish)** → **Phase 5 (Track C Editing, Rich Cells, Page-Split Pagination & Footnotes)** → **Phase 6 (Track B Multi-Tab Dialogs, Full Tab Dropdowns & Contextual Tabs)** → **Phase 7 (Track D HWP5 & Print/PDF + Track A Final Visual Regression Gate)**.
- Every phase ends with a mandatory Verifier Gate: `cargo test --workspace`, `cargo build --release`, line-cap check, `--capture-all` screenshot refresh, and `Hwp.exe` open/render spot-check.

---

## Track A: Visual, Chrome, Rulers, Status Bar & Reference Parity

**Goal**: Match Hancom Hangul 2018's window chrome, flat ribbon aesthetic, Quick Format Bar, interactive rulers, status bar, and refresh the stale 2026-11-23 reference screenshots.

### A1. Ribbon & Tab Strip Visual Alignment (`ribbon.rs`, `icons.rs`, new `quick_bar.rs <= 300L`)
- Remove heavy group boxes and bottom group captions in `ribbon_group()` (`icons.rs`), replacing them with HWP 2018's clean flat layout and subtle vertical hairline dividers.
- Refine Tab Strip (`ribbon.rs:13-220`):
  - Replace boxed gray `파일` button with clean flat `파일` label matching HWP 2018.
  - Replace bold `▼` with crisp compact `▾` carets; add right-side document close `×` button next to the ribbon fold chevron.
  - Split Table contextual tab into **2** purple contextual tabs matching `10_표_레이아웃/00_ribbon.png`: **`표 디자인`** (presets, borders, fill, header/banded toggles) + **`표 레이아웃`** (structure, merge/split, alignment, formulas, table ops).
  - Add contextual tabs for **`도형`**, **`그림`**, and **`주석`** (green pill when editing header/footer/footnote).
- Align Quick Format Bar (`서식 도구 상자`, extracted to `quick_bar.rs`):
  - Match HWP 2018 order: `[새 문서▾] [불러오기] [저장하기▾] [인쇄] [미리 보기] | [되돌리기▾] [다시 실행▾] | [스타일] [대표(언어)▾] [글꼴] [크기 pt] | [진하게][기울임][밑줄▾][취소선][글자색▾][형광펜▾] | [6종 정렬] | [줄간격 %]`.
  - Move `+ 문단` / `+ 표` and `장평`/`자간` sliders out of the default Quick Format Bar (keep them in `서식` / `입력` tabs so the bar matches original density).
- Hide left Outline panel by default (`show_left_panel: false`), evolving it into a multi-tab dockable **`작업 창`** (`문서 개요` / `스타일` / `메모` / `변경 이력` / `클립보드`).

### A2. Full Interactive Rulers (`new rulers.rs <= 300L`)
- Extract `draw_horizontal_ruler` & `draw_vertical_ruler` from `canvas.rs` into `rulers.rs`.
- Add top-left **Tab-Stop type toggle (`L` / `⊥` / `⫧` / `⫨`)** at the ruler intersection.
- Draw ruler ticks continuously across **both** gray margin zones (`3 2 1 | 1..15 | 16 17 18`).
- Add **3 draggable paragraph indent triangles** on the horizontal ruler (`첫 줄 들여쓰기` top triangle, `왼쪽 여백/내어쓰기` bottom triangle + square, `오른쪽 여백` right triangle) synced directly to active `Paragraph.{first_line_indent_pt, indent_level/left_margin_pt, right_indent_pt}`.
- Support clicking the horizontal ruler to add/drag/remove custom tab stops.

### A3. Authentic Status Bar & Scrollbar Controls (`canvas.rs`, `status_bar.rs <= 220L`)
- Left status bar fields matching HWP 2018: `1/N쪽` | `N단` | **`N줄`** | **`N칸`** (or **`(C4): 문자 입력`** inside tables) | `N글자` | `문자 입력` | `1/N 구역` | `삽입/수정` | clickable **`변경 내용 [기록 중지/기록 중]`** toggle.
- Right status bar controls: 3 view-mode icons (`쪽 윤곽`, `웹 모양`, `두 쪽 보기`), zoom range **`25%–400%`**, magnifying-glass zoom popup, `쪽 맞춤`/`폭 맞춤`.
- Add page-up / page-down jump buttons (`▲▲` / `▼▼`) beside the vertical scrollbar.

### A4. Visual Regression Gate
- Re-run `yachae-hangul.exe --capture-all hwpx-studio/docs/reference_screenshots` to replace stale 2026-11-23 captures and visually diff all 10 tabs + dialogs against `reference_screenshots_hwp2018/`.

---

## Track B: Core Dialogs, Tab Dropdown Menus & Ribbon Completeness

**Goal**: Close the dialog and menu depth gap against HWP 2018 across all 10 tabs.

### B1. Upgrade Existing Core Dialogs to Multi-Tab HWP 2018 Parity (`new dialogs_format.rs <= 350L`, `new dialogs_page.rs <= 350L`)
- **`글자 모양 (Alt+L)`**: Add tabs `기본 | 확장 | 테두리/배경`; add `언어` selector (`대표/한글/영문/한자/...`), `상대크기 %`, `글자 위치 %`, 10 attribute icon buttons (`진하게/기울임/밑줄/외곽선/그림자/양각/음각/위 첨자/아래 첨자/취소선`), full RGB/palette color picker, `설정(D)`/`취소` commit semantics (instead of mutating live without cancel).
- **`문단 모양 (Alt+T)`**: Add tabs `기본 | 확장 | 탭 설정 | 테두리/배경`; switch discrete `indent_level (0..5)` to continuous `left_margin_pt: f32`; add line spacing mode (`글자에 따라`/`고정 값`/`최소`), `줄 나눔 기준` (`한글 단위`: 글자/어절, `영어 단위`: 단어/글자), multi-paragraph preview, `설정(D)`/`취소`.
- **`편집 용지 (F7)`**: Add tabs `기본 | 줄 격자`; full paper size dropdown (A3/A4/A5/B4/B5/Letter/Legal/사용자 지정), `제본` (`왼쪽`/`맞쪽`/`위로` + `gutter_mm`), `적용 범위` (문서 전체 / 현재 구역), `설정(D)`/`취소`.
- **`모양 복사 (Alt+C)`**: Add `글자 스타일`, `문단 스타일`, and `셀 모양 복사` (`셀 속성`/`셀 테두리`/`셀 배경`) + `표에서 적용 대상` options matching `02_편집/02_모양_복사.png`.
- **`문서 정보 (Ctrl+Q,I)`**: Upgrade to 5 tabs (`일반 | 문서 요약 | 문서 통계 | 글꼴 정보 | 그림 정보`), add `설명` field and `오늘 날짜` button matching `12_tool_doc_info.png`.
- **`찾기 / 글자 바꾸기`**: Add step-by-step `다음 찾기 (F)` / `바꾸기 (R)` / `모두 바꾸기 (A)` with live in-document highlight & scroll-to-hit; add direction (`아래로/위로/문서 전체`), `온전한 낱말`, `띄어쓰기 무시`, `조건식 사용` (regex).
- **`환경 설정`**: Upgrade to tabbed dialog (`편집 | 파일 | 일반 | 글꼴 | 개체`) and persist settings to JSON (`%APPDATA%/yachae-hangul/settings.json`), including Recent Files list (`1..9`) shown in `[파일]` menu.

### B2. Missing High-Value Dialogs & Popups (`new dialogs_tools.rs <= 350L`)
- **`쪽 여백` Gallery** (6 HWP 2018 presets with miniature diagrams matching `06_쪽/04_쪽_여백.png`).
- **`쪽 번호 매기기` Dialog** (9-position diagram + `안쪽/바깥쪽`, number format `1,2,3 / I,II,III / 가,나,다`, `줄표 넣기`, `시작 번호` matching `06_쪽/10_쪽_번호_매기기.png`).
- **`쪽 테두리/배경` Dialog** (border line type/width/color/offsets + paper fill matching `06_쪽/09_쪽_테두리_배경.png`).
- **`단 설정` Dialog** (1..4+ columns, `일반/배분/평행 다단`, `구분선 넣기` style/width/color, custom widths & gap matching `06_쪽/16_단.png`).
- **`셀 나누기 (S)` Dialog** (split ANY cell — merged or unmerged — into arbitrary `R` rows × `C` cols matching `10_표_레이아웃/09_셀_나누기.png`).
- **`스타일 (F6)` & `스타일마당`** (user-defined named paragraph/char styles + preset packs: 논문/보고서/공문서/신문).
- **`표 만들기` Upgrade** (width/height sizing mode, `글자처럼 취급`, `표 마당` presets).
- **`문자표 (Ctrl+F10)` Upgrade** (Unicode block browser + Recent Chars + multi-char input buffer + caret insertion).
- **`상용구 (Ctrl+F3)` Upgrade** (editable/persistent user snippets with `준말 → 본말` expansion).
- **`하이퍼링크` Upgrade** (`표시할 문자열`, `설명할 문자열`, `웹 주소 / 파일 / 문서 내 책갈피 / 전자 우편`, clickable `Ctrl+Click` opening).
- **`열기/쓰기 암호` & `배포용 문서` Dialogs** (UI + encrypted HWPX ODF manifest support in Track D).

### B3. Full Classic Tab Dropdown Menus & File Menu Parity (`new tab_menus.rs <= 350L`)
- Extract `draw_tab_dropdown_menu` into `tab_menus.rs` and expand every tab dropdown (`파일`, `편집`, `보기`, `입력`, `서식`, `쪽`, `보안`, `검토`, `도구`, `표`) with icons, accelerator hints, classic submenus, Recent Files `1..9`, `문서 닫기 (Ctrl+F4)`, `끝 (Alt+X)`, `골라 붙이기 (Ctrl+Alt+V)`, `모두 선택 (Ctrl+A)`, `단 나누기 (Ctrl+Shift+Enter)`, `구역 나누기 (Alt+Shift+Enter)`, `표 뒤집기`, `표 나누기`/`붙이기`, `표를 문자열로`/`문자열을 표로`, `캡션`.

---

## Track C: Editing, Typography, Layout & Table Engine Parity

**Goal**: Close the deep interactive and typesetting gaps between `egui::TextEdit`-per-block and real word-processor behavior.

### C1. Continuous Editing Experience & Undo Granularity (`canvas.rs`, `state.rs`)
- **Typing Undo Coalescing**: Snapshot undo state on typing bursts (debounced by ~800ms or word boundary / block change) so `Ctrl+Z` undoes typed text cleanly instead of losing edits.
- **Seamless Cross-Paragraph Navigation & Selection**:
  - `ArrowUp` on row 0 moves caret to the last row of the previous paragraph; `ArrowDown` on the last row moves to row 0 of the next paragraph; `Ctrl+A` selects all blocks across the document.
  - **Pending Caret Format**: Toggling Bold/Italic/Underline/Color with a collapsed caret sets `pending_char_style` for subsequent typing (rather than reformatting the entire paragraph).
- **Rich OS Clipboard (`clipboard.rs` / `new clipboard_html.rs <= 250L`)**:
  - Add Windows `CF_HTML` + `CF_DIB`/PNG clipboard read/write alongside `CF_UNICODETEXT` so rich formatted text and screenshots copy/paste across Word, Hangul, and browsers, plus **`골라 붙이기 (Ctrl+Alt+V)`** (서식 유지 / 텍스트만 / HTML).

### C2. Typography Upgrades (`text_engine.rs`, `fonts.rs`)
- Enumerate installed system Korean/Latin fonts dynamically (not just 5 hardcoded names) with proper Regular/Bold/Italic weight resolution per family.
- Implement real **Tab Stops** (`\t` advances to next tab stop, supporting Left/Center/Right/Decimal alignment and dot/dash leaders).
- Render **extended `CharStyle` attributes**: superscript/subscript (`offset` + `relSz`), underline shape/color (single/double/dotted/wave), strikeout shape/color, text outline/shadow, and per-paragraph `한글 단위` (`글자` vs `어절`) & `영어 단위` (`단어` vs `글자`).

### C3. Flow Pagination, Page-Split Paragraphs/Tables & True Footnotes/Headers (`pagination.rs`, `canvas.rs`)
- **Fragmented Pagination (`PageFragment`)**: Allow long `Paragraph` blocks to split at row boundaries (`row_start..row_end`) and multi-row `Table` blocks to split at row boundaries (`row_start..row_end`, repeating header rows when `repeat_header == true`) across columns and pages!
- **Column Breaks & Multi-Section Support**: Add `Block::ColumnBreak` and `Block::SectionBreak(PageSettings)` so documents can mix portrait/landscape pages and 1/2/3-column sections in one file.
- **True Page-Bottom Footnotes & Margin Memos**:
  - Collect footnotes referenced on page `P`, reserve bottom-of-body space, draw the classic short horizontal separator rule, and render auto-numbered (`1)`, `2)`, ...) footnotes at the bottom of page `P` with superscript markers in body text.
  - Render memos in a dedicated right-margin callout gutter with connector lines (toggleable via `보기 > 메모`).
- **True Margin-Band Headers/Footers**: Render rich `Vec<Paragraph>` headers & footers inside the actual `header_mm` / `footer_mm` zones (supporting odd/even page variants and double-click in-place editing).

### C4. Rich 2D Table Engine & Floating Objects (`table_view.rs`, `new object_layout.rs <= 300L`)
- Upgrade `TableCell` from `text: String` + `bold: bool` to **`paragraphs: Vec<Paragraph>`** (preserving `text()`/`set_text()` convenience adapters for backward compatibility), unlocking full rich inline runs, lists, fonts, colors, and multi-paragraph cells!
- Add **arbitrary R×C cell splitting** (`Table::split_cell_grid(r, c, rows, cols)`), **per-edge borders** (`top/bottom/left/right` line style, width, color + diagonals), **row-height drag handles**, **transparent gridline toggle (`투명 선`)**, **table transpose (`표 뒤집기`)**, **table split/join**, **table ↔ text conversion**, and **formula engine** (sum/avg/product/min/max over cell ranges like `SUM(A1:A5)`).
- Add **Object Resize Handles & Text Wrapping** for `Image`, `Shape`, and `TextBox` (8 corner/edge drag handles, `글자처럼 취급` vs `자리 차지` / `어울림`, plus Line/Arrow/Polygon/Curve primitives).
- **True Inline Track Changes**: Store insertions/deletions as `RevisionMark` runs with author/timestamp, render colored underlines/strikethroughs, support 4 view modes (`원본`, `원본 및 변경 내용`, `최종본 및 변경 내용`, `최종본`) and `이전`/`다음`/`적용`/`적용 안 함`.

---

## Track D: File Format Fidelity (KS X 6101 HWPX, HWP 5.0 & Print/PDF)

**Goal**: Achieve lossless bidirectional compatibility with Hancom Hangul 2018 `.hwpx` files, complete `.hwp` 5.0 import, and real native Print / PDF export.

### D1. Lossless OWPML 1.4 (HWPX) Round-Trip (`writer.rs`, `reader.rs`, `model.rs`)
- **Native Drawing Objects**: Serialize `Shape` and `TextBox` as standard OWPML `<hp:rect>`, `<hp:ellipse>`, `<hp:polygon>`, `<hp:line>`, `<hp:curve>` with `<hp:drawText>` (instead of 1×1 `<hp:tbl>` proxies!), and parse native OWPML drawing shapes in `reader.rs` (keeping backward compatibility for legacy `"yachae-shape"`/`"yachae-textbox"` tables).
- **Full Structural Round-Trip**:
  - Persist & read `<hh:numberings>` / `<hh:bullets>` + `<hh:heading type="BULLET|NUMBER|OUTLINE">` instead of baking list markers as literal text.
  - Persist & read custom `<hh:styles>`, `<hh:tabProperties>`, `<hh:borderFills>` (per-edge border styles/widths/diagonals), extended `<hh:charPr>` (outline, shadow, emboss, engrave, sup/sub, underline/strikeout styles), and `<hp:line>` for `HorizontalRule`.
  - Persist & read multi-section packages (`Contents/section0.xml`, `section1.xml`, ..., updating `content.hpf` manifest/spine and `container.rdf`).
  - Persist & read rich `<hp:header>` / `<hp:footer>` (odd/even/both), `<hp:footNote>` / `<hp:endNote>`, `<hp:memo>`, `<hp:fieldBegin type="HYPERLINK|BOOKMARK">`, `<hp:equation>` (HWP equation script), nested tables, and `Preview/PrvImage.png` thumbnail.
  - Support ODF standard password encryption (`META-INF/manifest.xml` AES-256 + SHA-256) for `문서 암호 설정` and read-only distribution metadata.

### D2. Complete Legacy HWP 5.0 (`.hwp` / `.hwt`) Reader (`hwp5.rs`)
- Parse `\x05HwpSummaryInformation` (OLE2 Property Set stream) so `title`, `creator`, `subject`, `keywords`, `created_date`, `modified_date` load accurately from real Hancom `.hwp`/`.hwt` files.
- Parse `rowSpan`, cell borders/fills, cell alignments, and column widths in `parse_table_subtree`.
- Parse `BinData/*` embedded images (`HWPTAG_SHAPE_COMPONENT_PICTURE` + `HWPTAG_BIN_DATA`), paragraph margins/indents/spacing in `HWPTAG_PARA_SHAPE`, headers/footers (`head`/`foot` ctrl headers), footnotes (`fn  `), and `ViewText` distribution-document stream decryption (documented in Hancom's public HWP 5.0 spec).

### D3. Native Print & Direct PDF Export (`new pdf_export.rs <= 350L`)
- Implement pure-Rust **PDF 1.4 export** (using the exact `pagination.rs` layout + embedded TrueType subsetting / Unicode font embedding) for `파일 > PDF로 저장하기(F)...` and integrated print preview.
- Add native Windows Print dialog / GDI print pipeline (or print rendered PDF directly via Win32 Shell/Print API) instead of launching a temporary HTML file in the web browser.

---

## Verification & Parity Gates (Per Phase)

| Phase | Target Tracks | Acceptance Gate |
| :--- | :--- | :--- |
| **Phase 4** | Track A1–A3 (Chrome, Rulers, Status Bar) + Track D1 (Native Shapes, Lists, Multi-Section HWPX) | `cargo test --workspace` green; `--capture-all` refreshed & visually verified vs. `reference_screenshots_hwp2018/`; `Hwp.exe` renders `sample.hwpx` shapes/tables/colors accurately. |
| **Phase 5** | Track C1–C4 (Typing Undo, Rich Table Cells, Page-Split Pagination, True Footnotes/Memos, Rich Clipboard) | Unit tests for cross-page paragraph/table splits, rich cell HWPX round-trip, footnote placement, and typing undo coalescing; zero line-cap violations (`<= 350L` per new module). |
| **Phase 6** | Track B1–B3 (Multi-Tab `Alt+L`/`Alt+T`/`F7`, Missing ~12 High-Value Dialogs, Full Tab Dropdowns & Settings Persistence) | Every advertised shortcut & control functional; settings & recent files persist across restart; refreshed `--capture-all` captures every new dialog. |
| **Phase 7** | Track D2–D3 (Full HWP 5.0 Import + Native PDF Export & Print + ODF Password Encryption) | Real Hancom `.hwt`/`.hwp` corpus (`EPOST00–13.hwt`, `normal.hwt`) imports with accurate metadata/margins/tables/images; PDF export produces valid multi-page Korean PDF; encrypted HWPX opens in HWP 2018. |
