@{
    HwpProcessName = 'Hwp'
    DefaultHwpExe = 'C:\Program Files (x86)\Hnc\Office 2018\HOffice100\Bin\Hwp.exe'
    HwpExeCandidates = @(
        'C:\Program Files (x86)\Hnc\Office 2018\HOffice100\Bin\Hwp.exe',
        'C:\Program Files\Hnc\Office 2018\HOffice100\Bin\Hwp.exe'
    )
    RelativePaths = @{
        DocPath = 'sample.hwpx'
        RefDir  = 'docs\reference_screenshots_hwp2018'
        OutRoot = 'docs\reference_screenshots_hwp2018\by_tab'
        CapExe  = 'scripts\win_capture.exe'
    }
    Window = @{
        MaxWidth         = 1600
        MaxHeight        = 1000
        ScreenMarginX    = 80
        ScreenMarginY    = 100
        MainClassPrefix  = 'HwndWrapper[Hwp.exe'
        StartupPollTries = 30
        StartupPollMs    = 500
    }
    DelaysMs = @{
        AfterKill         = 400
        StartupSettle     = 3000
        AfterResize       = 1000
        AfterMaximize     = 700
        AfterTabClick     = 650
        AfterCrawlTab     = 600
        AfterDropdown     = 550
        AfterFileMenu     = 750
        AfterTableClick   = 700
        AfterBodyClick    = 450
        AfterDialogOpen   = 900
        AfterToolClick    = 600
        AfterDismiss      = 250
        AfterTabRestore   = 400
        BeforeClose       = 900
    }
    ClickRatios = @{
        TablePrimaryX   = 0.45
        TablePrimaryY   = 0.56
        TableFallbackX  = 0.40
        TableFallbackY  = 0.62
        BodyX           = 0.42
        BodyY           = 0.41
    }
    UIA = @{
        TabBarYMin                    = 25
        TabBarYMax                    = 90
        MenuTabYMin                   = 15
        MenuTabYMax                   = 95
        TabMaxHeight                  = 52
        MenuTabMaxHeight              = 45
        RibbonControlYMin             = 85
        RibbonControlYMax             = 198
        RibbonDumpYMin                = 80
        RibbonDumpYMax                = 215
        MinButtonSize                 = 14
        MaxButtonWidth                = 220
        MaxControlNameLength          = 32
        DedupeBucketPx                = 18
        ContextTabOffsetMin           = 4
        ContextTabOffsetMax           = 420
        ContextTabMinWidth            = 20
        ContextTabMaxWidth            = 140
        ContextTabMinHeight           = 18
        ContextTabMaxHeight           = 52
        TopTabPattern                 = '^(파일|편집|보기|입력|서식|쪽|보안|검토|도구|도형|표|표 디자인|표 레이아웃|차트|그림|글맵시)$'
        RibbonControlTypes            = @(
            'ControlType.Button',
            'ControlType.MenuItem',
            'ControlType.SplitButton',
            'ControlType.CheckBox',
            'ControlType.ComboBox',
            'ControlType.TabItem'
        )
        SecondaryIgnorePrefixes       = @('UAC_')
        SecondaryIgnoreSubstrings     = @('Tooltip', 'IME', 'Cicero')
    }
    Crawl = @{
        MenuTabNames = @('파일', '편집', '보기', '입력', '서식', '쪽', '보안', '검토', '도구', '도형')
        TabTargets = @(
            @{ Key = '편집'; File = '02_tab_edit.png' },
            @{ Key = '보기'; File = '03_tab_view.png' },
            @{ Key = '입력'; File = '04_tab_insert.png' },
            @{ Key = '서식'; File = '05_tab_format.png' },
            @{ Key = '쪽';   File = '06_tab_page.png' },
            @{ Key = '보안'; File = '07_tab_security.png' },
            @{ Key = '검토'; File = '08_tab_review.png' },
            @{ Key = '도구'; File = '09_tab_tools.png' },
            @{ Key = '도형'; File = '10_tab_shape.png' }
        )
        StandardTabs = @(
            @{ Key = '편집'; Folder = '02_편집' },
            @{ Key = '보기'; Folder = '03_보기' },
            @{ Key = '입력'; Folder = '04_입력' },
            @{ Key = '서식'; Folder = '05_서식' },
            @{ Key = '쪽';   Folder = '06_쪽' },
            @{ Key = '보안'; Folder = '07_보안' },
            @{ Key = '검토'; Folder = '08_검토' },
            @{ Key = '도구'; Folder = '09_도구' }
        )
        RibbonSkipNames = @(
            'ToolBox', 'ToolBar', 'ToolBoxGallery', 'List', '위로', '아래로', '우측 스크롤 버튼',
            '오피스 커뮤니케이터', '넷피스 24', '한컴 애셋', '한컴 툴즈', '프레젠테이션',
            '번역', '공인 인증서로 문서 암호화', '공인 인증서로 전자 서명',
            '보안 문서로 저장', '편집 화면 나누기', '창 배열', '창 전환',
            '새 문서', '불러오기', '저장하기', '인쇄', '미리 보기', '되돌리기', '다시 실행',
            '대표', '함초롬바탕', '10.5', '닫기', '최소화', '최대화'
        )
        Missing3SkipNames = @(
            'ToolBox', 'ToolBar', 'ToolBoxGallery', 'List', '위로', '아래로', '우측 스크롤 버튼',
            '넷피스 24', '한컴 애셋', '한컴 툴즈', '프레젠테이션', '번역',
            '새 문서', '불러오기', '저장하기', '인쇄', '미리 보기', '되돌리기', '다시 실행',
            '대표', '함초롬바탕', '10.5', '닫기'
        )
        CheckboxExtraRestore = @('회색조', '작업 창')
        EditModeTools        = @('바탕쪽', '머리말', '꼬리말')
    }
    Dialogs = @(
        @{ Name = '문서 정보 (Ctrl+Q,I)';    File = '12_tool_doc_info.png';         Steps = @(@{ Kind = 'Chord'; Mod = 0x11; Vk = 0x51 }, @{ Kind = 'Wait'; Ms = 150 }, @{ Kind = 'Tap'; Vk = 0x49 }) },
        @{ Name = '편집 용지 (F7)';          File = '13_tool_page_setup_f7.png';    Steps = @(@{ Kind = 'Tap'; Vk = 0x76 }) },
        @{ Name = '글자 모양 (Alt+L)';       File = '14_tool_char_shape_alt_l.png'; Steps = @(@{ Kind = 'Chord'; Mod = 0x12; Vk = 0x4C }) },
        @{ Name = '문단 모양 (Alt+T)';       File = '15_tool_para_shape_alt_t.png'; Steps = @(@{ Kind = 'Chord'; Mod = 0x12; Vk = 0x54 }) },
        @{ Name = '찾기 (Ctrl+F)';           File = '16_tool_find_replace.png';     Steps = @(@{ Kind = 'Chord'; Mod = 0x11; Vk = 0x46 }) },
        @{ Name = '표 만들기 (Ctrl+N,T)';    File = '17_tool_table_dialog.png';     Steps = @(@{ Kind = 'Chord'; Mod = 0x11; Vk = 0x4E }, @{ Kind = 'Wait'; Ms = 150 }, @{ Kind = 'Tap'; Vk = 0x54 }) },
        @{ Name = '수식 편집기 (Ctrl+N,M)';   File = '18_tool_equation_dialog.png';  Steps = @(@{ Kind = 'Chord'; Mod = 0x11; Vk = 0x4E }, @{ Kind = 'Wait'; Ms = 150 }, @{ Kind = 'Tap'; Vk = 0x4D }) },
        @{ Name = '문자표 (Ctrl+F10)';       File = '19_tool_char_map.png';         Steps = @(@{ Kind = 'Chord'; Mod = 0x11; Vk = 0x79 }) },
        @{ Name = '하이퍼링크 (Ctrl+K,H)';   File = '20_tool_hyperlink.png';        Steps = @(@{ Kind = 'Chord'; Mod = 0x11; Vk = 0x4B }, @{ Kind = 'Wait'; Ms = 150 }, @{ Kind = 'Tap'; Vk = 0x48 }) },
        @{ Name = '머리말/꼬리말 (Ctrl+N,H)'; File = '21_tool_header_footer.png';   Steps = @(@{ Kind = 'Chord'; Mod = 0x11; Vk = 0x4E }, @{ Kind = 'Wait'; Ms = 150 }, @{ Kind = 'Tap'; Vk = 0x48 }) },
        @{ Name = '맞춤법 (F8)';             File = '22_tool_proof_spell.png';      Steps = @(@{ Kind = 'Tap'; Vk = 0x77 }) },
        @{ Name = '상용구 (Ctrl+F3)';        File = '23_tool_snippet_ctrl_f3.png';  Steps = @(@{ Kind = 'Chord'; Mod = 0x11; Vk = 0x72 }) },
        @{ Name = '한자 변환 (F9)';          File = '24_tool_hanja_f9.png';         Steps = @(@{ Kind = 'Tap'; Vk = 0x78 }) }
    )
}
