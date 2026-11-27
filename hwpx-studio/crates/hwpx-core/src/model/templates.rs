use super::block_enums::{Alignment, HeadingLevel, ListKind, TableStylePreset};
use super::blocks::{Block, TextBoxBlock};
use super::document::{now_iso, Document};
use super::page::{Metadata, PageSettings};
use super::page_enums::PageNumberPos;
use super::paragraph::Paragraph;
use super::styles::{CharStyle, Run};
use super::table::Table;
use super::table_cell::{TableCell, TableRow};

impl Document {
    pub fn new_sample() -> Self {
        let mut doc = Self {
            metadata: Metadata {
                title: "야채한글 소개 문서".to_string(),
                creator: "야채한글 사용자".to_string(),
                subject: "KS X 6101 HWPX 표준 문서".to_string(),
                keywords: "야채한글, HWPX, KS X 6101".to_string(),
                language: "ko".to_string(),
                created_date: now_iso(),
                modified_date: now_iso(),
                read_only: false,
                description: String::new(),
                password_hash: None,
            },
            page: PageSettings::a4(),
            blocks: vec![
                Block::Paragraph(Paragraph {
                    heading: HeadingLevel::H1,
                    alignment: Alignment::Left,
                    runs: vec![Run::styled(
                        "야채한글 (HWPX) 문서 편집기",
                        CharStyle {
                            font_name: "함초롬돋움".to_string(),
                            font_size_pt: 20.0,
                            bold: true,
                            text_color: "#1B4F72".to_string(),
                            ..CharStyle::default()
                        },
                    )],
                    ..Paragraph::new_text("")
                }),
                Block::Paragraph(Paragraph {
                    heading: HeadingLevel::Body,
                    alignment: Alignment::Justify,
                    runs: vec![
                        Run::styled("이 문서는 ", CharStyle::default()),
                        Run::styled(
                            "KS X 6101 (OWPML / HWPX)",
                            CharStyle {
                                bold: true,
                                text_color: "#2B7CD3".to_string(),
                                ..CharStyle::default()
                            },
                        ),
                        Run::styled(
                            " 표준 형식으로 작성되었으며, ",
                            CharStyle::default(),
                        ),
                        Run::styled(
                            "문장 내 단어별 서식(굵게·색상·형광펜)",
                            CharStyle {
                                bold: true,
                                highlight_color: Some("#FEF08A".to_string()),
                                ..CharStyle::default()
                            },
                        ),
                        Run::styled(
                            "과 한글 2018 호환 표·도형 편집을 지원합니다.",
                            CharStyle::default(),
                        ),
                    ],
                    ..Paragraph::new_text("")
                }),
                Block::Paragraph(Paragraph {
                    heading: HeadingLevel::H2,
                    alignment: Alignment::Left,
                    runs: vec![Run::styled(
                        "1. 주요 지원 기능",
                        CharStyle {
                            font_name: "함초롬돋움".to_string(),
                            font_size_pt: 14.0,
                            bold: true,
                            text_color: "#2B7CD3".to_string(),
                            ..CharStyle::default()
                        },
                    )],
                    ..Paragraph::new_text("")
                }),
                Block::Table(Table {
                    style: TableStylePreset::HancomBlue,
                    col_weights: vec![0.8, 1.8, 1.4],
                    rows: vec![
                        TableRow {
                            cells: vec![
                                TableCell::header("구분"),
                                TableCell::header("지원 기능"),
                                TableCell::header("비고"),
                            ],
                        },
                        TableRow {
                            cells: vec![
                                TableCell::text("문서 표준"),
                                TableCell::text("HWPX (KS X 6101)"),
                                TableCell::text("OCF ZIP + OWPML XML"),
                            ],
                        },
                        TableRow {
                            cells: vec![
                                TableCell::text("편집 도구"),
                                TableCell::text("서식 · 표 · 그림 · 글상자 · 문자표 · 머리말/꼬리말"),
                                TableCell::text("다중 문서 탭 지원"),
                            ],
                        },
                        TableRow {
                            cells: vec![
                                TableCell::text("보안 · 검토"),
                                TableCell::text("개인정보 가리기 · 글자 수(원고지) · 맞춤법 · 메모"),
                                TableCell::text("HTML / Markdown 변환"),
                            ],
                        },
                    ],
                }),
                Block::TextBox(TextBoxBlock {
                    title: "안내 (글상자)".to_string(),
                    text: "상단 리본의 [파일·편집·보기·입력·서식·쪽·보안·검토·도구] 탭에서 한글 2018의 핵심 기능을 모두 바로 사용할 수 있습니다.".to_string(),
                    border_color: "#2B7CD3".to_string(),
                    fill_color: "#F0F7FF".to_string(),
                    alignment: Alignment::Left,
                    ..TextBoxBlock::default()
                }),
            ],
            revisions: Vec::new(),
            styles: Self::default_styles(),
            warnings: Vec::new(),
        };
        doc.page.header_text = "야채한글 문서".to_string();
        doc.page.page_number_pos = PageNumberPos::BottomCenter;
        doc.touch_modified();
        doc
    }

    pub fn template_report() -> Self {
        let mut doc = Self::empty();
        doc.metadata.title = "업무 보고서".to_string();
        doc.page.header_text = "업무 보고서".to_string();
        doc.page.page_number_pos = PageNumberPos::BottomCenter;
        doc.blocks = vec![
            Block::Paragraph(Paragraph {
                heading: HeadingLevel::H1,
                alignment: Alignment::Center,
                runs: vec![Run::styled(
                    "2026년 프로젝트 추진 보고서",
                    CharStyle {
                        font_size_pt: 22.0,
                        bold: true,
                        ..CharStyle::default()
                    },
                )],
                ..Paragraph::new_text("")
            }),
            Block::HorizontalRule,
            Block::Table(Table {
                style: TableStylePreset::HancomBlue,
                col_weights: vec![0.8, 1.2, 0.8, 1.2],
                rows: vec![
                    TableRow {
                        cells: vec![
                            TableCell::header("작성일자"),
                            TableCell::text(chrono::Local::now().format("%Y년 %m월 %d일").to_string()),
                            TableCell::header("작성자"),
                            TableCell::text("담당자"),
                        ],
                    },
                    TableRow {
                        cells: vec![
                            TableCell::header("소속 부서"),
                            TableCell::text("기획개발팀"),
                            TableCell::header("문서 번호"),
                            TableCell::text("YC-2026-001"),
                        ],
                    },
                ],
            }),
            Block::Paragraph(Paragraph::new_heading(HeadingLevel::H2, "1. 추진 배경 및 목적")),
            Block::Paragraph(Paragraph::new_text("본 보고서의 추진 배경과 핵심 목표를 작성합니다.")),
            Block::Paragraph(Paragraph::new_heading(HeadingLevel::H2, "2. 주요 추진 현황")),
            Block::Paragraph(Paragraph {
                list_kind: ListKind::Bullet,
                ..Paragraph::new_text("세부 과제 1: 일정 및 진행률 점검")
            }),
            Block::Paragraph(Paragraph {
                list_kind: ListKind::Bullet,
                ..Paragraph::new_text("세부 과제 2: 품질 검증 및 피드백 반영")
            }),
            Block::Paragraph(Paragraph::new_heading(HeadingLevel::H2, "3. 향후 계획")),
            Block::Paragraph(Paragraph::new_text("다음 마일스톤과 필요 지원 사항을 정리합니다.")),
        ];
        doc
    }

    pub fn template_official() -> Self {
        let mut doc = Self::empty();
        doc.metadata.title = "공문서".to_string();
        doc.blocks = vec![
            Block::Paragraph(Paragraph {
                heading: HeadingLevel::H1,
                alignment: Alignment::Center,
                runs: vec![Run::styled(
                    "기 관 명 (야채한글)",
                    CharStyle {
                        font_size_pt: 18.0,
                        bold: true,
                        ..CharStyle::default()
                    },
                )],
                ..Paragraph::new_text("")
            }),
            Block::Paragraph(Paragraph::new_text("수신: 관계 기관장")),
            Block::Paragraph(Paragraph::new_text("(경유)")),
            Block::Paragraph(Paragraph {
                runs: vec![Run::styled(
                    "제목: 협조 요청의 건",
                    CharStyle {
                        bold: true,
                        ..CharStyle::default()
                    },
                )],
                ..Paragraph::new_text("")
            }),
            Block::HorizontalRule,
            Block::Paragraph(Paragraph::new_text("1. 귀 기관의 무궁한 발전을 기원합니다.")),
            Block::Paragraph(Paragraph::new_text("2. 아래와 같이 협조를 요청하오니 검토 후 회신하여 주시기 바랍니다.")),
            Block::Paragraph(Paragraph {
                indent_level: 1,
                ..Paragraph::new_text("가. 일시: 2026년 11월 중")
            }),
            Block::Paragraph(Paragraph {
                indent_level: 1,
                ..Paragraph::new_text("나. 내용: 세부 협조 사항 기재")
            }),
            Block::Paragraph(Paragraph {
                alignment: Alignment::Right,
                ..Paragraph::new_text("끝.")
            }),
        ];
        doc
    }

    pub fn template_minutes() -> Self {
        let mut doc = Self::empty();
        doc.metadata.title = "회의록".to_string();
        doc.blocks = vec![
            Block::Paragraph(Paragraph {
                heading: HeadingLevel::H1,
                alignment: Alignment::Center,
                runs: vec![Run::styled(
                    "회 의 록",
                    CharStyle {
                        font_size_pt: 20.0,
                        bold: true,
                        ..CharStyle::default()
                    },
                )],
                ..Paragraph::new_text("")
            }),
            Block::Table(Table {
                style: TableStylePreset::YachaeGreen,
                col_weights: vec![0.8, 1.2, 0.8, 1.2],
                rows: vec![
                    TableRow {
                        cells: vec![
                            TableCell::header("회의명"),
                            TableCell::text("주간 정기 회의"),
                            TableCell::header("일시"),
                            TableCell::text(chrono::Local::now().format("%Y-%m-%d 10:00").to_string()),
                        ],
                    },
                    TableRow {
                        cells: vec![
                            TableCell::header("장소"),
                            TableCell::text("대회의실"),
                            TableCell::header("참석자"),
                            TableCell::text("팀원 전원"),
                        ],
                    },
                ],
            }),
            Block::Paragraph(Paragraph::new_heading(HeadingLevel::H2, "1. 논의 안건")),
            Block::Paragraph(Paragraph {
                list_kind: ListKind::Numbered,
                ..Paragraph::new_text("주요 이슈 공유")
            }),
            Block::Paragraph(Paragraph {
                list_kind: ListKind::Numbered,
                ..Paragraph::new_text("차주 일정 확정")
            }),
            Block::Paragraph(Paragraph::new_heading(HeadingLevel::H2, "2. 결정 사항 및 Action Items")),
            Block::Paragraph(Paragraph::new_text("담당자별 실행 항목과 기한을 기록합니다.")),
        ];
        doc
    }

}
