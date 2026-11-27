use std::path::PathBuf;

use hwpx_core::{
    from_markdown, read_document_file, to_html, to_markdown, write_hwpx_file, write_pdf_file,
    Block, BlockAlign, ImageBlock,
};

use super::{DocumentTab, YachaeApp};

fn ensure_hwpx_ext(mut path: PathBuf) -> PathBuf {
    if path.extension().is_none() {
        path.set_extension("hwpx");
    }
    path
}

impl YachaeApp {
    fn suggested_hwpx_name(&self, suffix: &str) -> String {
        let base = self
            .current()
            .source_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&self.current().doc.metadata.title);
        format!("{}{suffix}.hwpx", base.replace(['/', '\\', ':'], "_"))
    }

    fn export_text_via_dialog(
        &mut self,
        filter_label: &str,
        exts: &[&str],
        default_name: &str,
        content: &str,
        ok_label: &str,
    ) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(filter_label, exts)
            .set_file_name(default_name)
            .save_file()
        {
            match std::fs::write(&path, content) {
                Ok(()) => self.status_message = format!("{ok_label}: {}", path.display()),
                Err(err) => self.status_message = format!("내보내기 오류: {err}"),
            }
        }
    }

    pub fn action_print_pdf(&mut self) {
        let tmp = std::env::temp_dir().join("yachae_hangul_print.pdf");
        if write_pdf_file(&self.current().doc, &tmp).is_ok() {
            crate::platform::open_local_file(&tmp);
            self.status_message = format!("인쇄용 PDF 출력 완료: {}", tmp.display());
        } else {
            self.status_message = "인쇄용 PDF 생성 실패".to_string();
        }
    }

    pub fn action_open(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("한글 문서 (*.hwpx, *.hwp)", &["hwpx", "hwp"])
            .add_filter("KS X 6101 문서 (*.hwpx)", &["hwpx"])
            .add_filter("한글 5.0 문서 (*.hwp)", &["hwp"])
            .add_filter("모든 파일", &["*"])
            .pick_file()
        {
            match read_document_file(&path) {
                Ok(doc) => {
                    let is_hwp = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .map(|s| s.eq_ignore_ascii_case("hwp"))
                        .unwrap_or(false);
                    let warns = doc.warnings.len();
                    let save_path = if is_hwp { None } else { Some(path.clone()) };
                    let mut tab = DocumentTab::new(doc, save_path);
                    tab.source_path = Some(path.clone());
                    self.tabs.push(tab);
                    self.active_tab = self.tabs.len() - 1;
                    self.record_recent_file(&path);
                    self.status_message = if is_hwp {
                        format!(
                            "HWP 5.0 열림: {} (저장 시 .hwpx로 변환됩니다)",
                            path.display()
                        )
                    } else if warns == 0 {
                        format!("열림: {}", path.display())
                    } else {
                        format!("열림: {} (경고 {warns}건)", path.display())
                    };
                }
                Err(err) => {
                    self.status_message = format!("열기 오류: {err}");
                }
            }
        }
    }

    pub fn action_save(&mut self) {
        let existing_path = self.current().file_path.clone();
        if let Some(path) = existing_path {
            self.current_mut().doc.touch_modified();
            match write_hwpx_file(&self.current().doc, &path) {
                Ok(()) => {
                    self.current_mut().dirty = false;
                    self.record_recent_file(&path);
                    self.status_message = format!("저장됨: {}", path.display());
                }
                Err(err) => self.status_message = format!("저장 오류: {err}"),
            }
        } else {
            self.action_save_as();
        }
    }

    pub fn action_save_as(&mut self) {
        let suggested = self.suggested_hwpx_name("");
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("한글 문서 (*.hwpx)", &["hwpx"])
            .set_file_name(&suggested)
            .save_file()
        {
            let path = ensure_hwpx_ext(path);
            self.current_mut().doc.touch_modified();
            match write_hwpx_file(&self.current().doc, &path) {
                Ok(()) => {
                    let tab = self.current_mut();
                    tab.file_path = Some(path.clone());
                    tab.source_path = Some(path.clone());
                    tab.dirty = false;
                    self.record_recent_file(&path);
                    self.status_message = format!("저장됨: {}", path.display());
                }
                Err(err) => self.status_message = format!("저장 오류: {err}"),
            }
        }
    }

    pub fn action_insert_image(&mut self) {
        if self.is_read_only() {
            self.status_message = "읽기 전용 문서입니다.".to_string();
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("그림 파일 (*.png, *.jpg)", &["png", "jpg", "jpeg"])
            .pick_file()
        {
            match std::fs::read(&path) {
                Ok(bytes) => {
                    let ext = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("png")
                        .to_ascii_lowercase();
                    let mime = if ext == "jpg" || ext == "jpeg" {
                        "image/jpeg"
                    } else {
                        "image/png"
                    };
                    let id = format!("image{}", self.next_image_seq);
                    self.next_image_seq += 1;
                    let filename = format!("{id}.{ext}");
                    let caption = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("그림")
                        .to_string();
                    let block = Block::Image(ImageBlock {
                        id,
                        filename,
                        mime_type: mime.to_string(),
                        width_mm: 110.0,
                        caption,
                        bytes,
                        alignment: BlockAlign::Center,
                        wrap_mode: hwpx_core::ObjectWrap::TopAndBottom,
                    });
                    self.insert_block_after_selected(block, "그림 삽입");
                }
                Err(err) => self.status_message = format!("그림 읽기 실패: {err}"),
            }
        }
    }

    pub fn action_import_markdown(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown (*.md)", &["md", "markdown", "txt"])
            .pick_file()
        {
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    let title = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("가져온 문서");
                    let doc = from_markdown(&text, title);
                    self.open_new_tab(doc, &format!("Markdown 가져옴: {}", path.display()));
                }
                Err(err) => self.status_message = format!("Markdown 읽기 실패: {err}"),
            }
        }
    }

    pub fn action_export_markdown(&mut self) {
        let md = to_markdown(&self.current().doc);
        self.export_text_via_dialog("Markdown (*.md)", &["md"], "document.md", &md, "Markdown 내보냄");
    }

    pub fn action_save_distribution(&mut self) {
        let suggested = self.suggested_hwpx_name("_배포용");
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("배포용 한글 문서 (*.hwpx)", &["hwpx"])
            .set_file_name(&suggested)
            .save_file()
        {
            let path = ensure_hwpx_ext(path);
            let mut dist_doc = self.current().doc.clone();
            dist_doc.metadata.read_only = true;
            dist_doc.touch_modified();
            match write_hwpx_file(&dist_doc, &path) {
                Ok(()) => {
                    self.status_message = format!("배포용(읽기 전용) HWPX 저장됨: {}", path.display());
                }
                Err(err) => self.status_message = format!("배포용 저장 오류: {err}"),
            }
        }
    }

    pub fn action_export_pdf(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("document.pdf")
            .add_filter("PDF 문서 (*.pdf)", &["pdf"])
            .save_file()
        {
            match write_pdf_file(&self.current().doc, &path) {
                Ok(()) => self.status_message = format!("PDF 저장 완료: {}", path.display()),
                Err(err) => self.status_message = format!("PDF 저장 오류: {err}"),
            }
        }
    }

    pub fn action_export_html(&mut self) {
        let html = to_html(&self.current().doc);
        self.export_text_via_dialog(
            "HTML / 인쇄용 문서 (*.html)",
            &["html", "htm"],
            "document.html",
            &html,
            "HTML 내보냄",
        );
    }

    pub fn action_print_preview(&mut self) {
        self.show_print_dialog = true;
    }

    pub fn action_compare_with_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("비교할 한글 문서 (*.hwpx, *.hwp)", &["hwpx", "hwp"])
            .pick_file()
        {
            match read_document_file(&path) {
                Ok(other) => {
                    self.compare_title = path.display().to_string();
                    self.compare_diff = hwpx_core::diff_documents(&self.current().doc, &other);
                    self.show_compare_dialog = true;
                }
                Err(err) => self.status_message = format!("비교 파일 열기 실패: {err}"),
            }
        }
    }
}
