# 야채한글 (Yachae Hangul / `hwpx-studio`)

> **언어:** [English (README.md)](README.md) | 한국어

안녕하세요! **야채한글(Yachae Hangul)**은 Rust로 만들어진 빠르고 가벼운 데스크톱 한글 워드프로세서(`yachae-hangul`)와 명령줄 문서 변환 도구(`hwpx-cli`)입니다.

프로그래밍을 전혀 몰라도 괜찮아요! 아래에서 사용 중인 운영체제를 고른 뒤, 순서대로 천천히 따라 하시면 누구나 쉽게 설치하고 바로 실행할 수 있습니다.

---

## 야채한글(`hwpx-studio`)은 어떤 프로그램인가요?

- **두 가지 도구가 함께 들어 있어요:**
  - **`yachae-hangul`** — 한컴 한글 2018 스타일의 익숙한 리본 메뉴, 개요 사이드바, 문서 탭을 갖춘 데스크톱 한글 편집기입니다.
  - **`hwpx-cli`** — 터미널에서 문서 정보를 확인하거나 여러 파일을 빠르게 변환할 때 쓰는 선택형 명령줄 도구입니다.
- **넓은 한글 문서 호환성:**
  - 국가 표준 **KS X 6101 (`.hwpx`)** 문서를 열고 저장할 수 있습니다(한컴오피스 한글 2018 이상과 호환).
  - 구버전 **HWP 5.0 (`.hwp`)** 파일도 열 수 있으며, 표준 `.hwpx` 파일로 변환할 수 있습니다.
  - **마크다운(`.md`)** 불러오기/내보내기와 **HTML(`.html`)** 내보내기를 지원합니다.
- **핵심 한글 편집 기능:**
  - **6가지 한글 문단 정렬:** `양쪽`, `왼쪽`, `가운데`, `오른쪽`, `배분`, `나눔` 정렬을 모두 지원합니다.
  - **한글 조판 지원:** 한글 어절/글자 줄바꿈과 글자 가로 비율 조절(`장평`)을 지원합니다.
  - **2차원 병합 표 편집:** 셀 합치기(`row_span` / `col_span`), 9방향 셀 정렬, 셀 배경색(음영), `F5` 셀 블록 선택을 지원합니다.
  - **빠른 서식과 쪽 레이아웃:** `Alt+C` `모양 복사`, A4/레터 용지 기준 자동 페이지 나누기, **1~3단(`다단`)** 레이아웃을 지원합니다.
  - **스킨 테마:** `기본 스킨 (한컴 블루)`, `파스텔 스킨 (야채 민트)`, `어두운 스킨 (다크)` 중에서 언제든 바꿀 수 있습니다.

---

## 빠른 이동 — 내 컴퓨터 운영체제 고르기

| 운영체제 | 가장 빠른 시작 방법 | 예상 소요 시간 | 가이드 바로 가기 |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11** | 미리 빌드된 `.exe` 더블클릭(파일이 있는 경우) 또는 Rust로 빌드 | 1분(미리 빌드됨) / 약 10분(첫 빌드) | [Windows 설치 방법](#windows-설치-방법-windows-10-11) |
| **macOS (Apple Silicon 및 Intel)** | 기본 제공 macOS `.app` 생성 스크립트 실행 | 약 8~10분(첫 빌드) | [macOS 설치 방법](#macos-설치-방법-apple-silicon-m1-m4-및-intel) |
| **Linux (Ubuntu, Fedora, Arch)** | GUI 라이브러리 + 한글 나눔 글꼴 설치 후 빌드 | 약 8~10분(첫 빌드) | [Linux 설치 방법](#linux-설치-방법-ubuntu-debian-mint-fedora-arch) |

---

## 시작하기 전에 — 프로그램 파일 내려받기

먼저 아래 두 가지 방법 중 **편한 방법 하나**를 골라 `hwpx-studio` 폴더를 내 컴퓨터에 준비해 주세요.

### 방법 1: ZIP 압축 파일로 내려받기 (초보자에게 가장 쉬워요)

1. 저장소 페이지에서 프로젝트 ZIP 파일을 내려받습니다(**Code → Download ZIP** 클릭).
2. **다운로드(Downloads)** 폴더에서 내려받은 `.zip` 파일을 찾습니다.
3. 압축을 풉니다:
   - **Windows:** `.zip` 파일을 마우스 오른쪽 버튼으로 클릭 → **압축 풀기...** 클릭 → **압축 풀기** 클릭.
   - **macOS:** `.zip` 파일을 더블클릭하면 바로 옆에 일반 폴더가 생깁니다.
   - **Linux:** `.zip` 파일을 마우스 오른쪽 버튼으로 클릭 → **여기에 압축 풀기** 클릭.
4. 압축이 풀린 폴더를 열고, 그 안의 **`hwpx-studio`** 폴더를 찾습니다.

### 방법 2: Git으로 내려받기 (선택 사항)

컴퓨터에 `git`이 이미 설치되어 있다면 터미널에서 아래 명령어를 입력해도 됩니다:

```bash
git clone <repository-url>
cd <repository-folder>/hwpx-studio
```

### `hwpx-studio` 폴더에서 터미널 여는 방법

아래 설치 과정에서 `hwpx-studio` 폴더 안에서 명령어를 붙여 넣는 단계가 나옵니다. 운영체제별로 가장 쉬운 방법은 다음과 같습니다.

- **Windows:** **파일 탐색기**에서 `hwpx-studio` 폴더를 엽니다 → 위쪽 **주소 표시줄**(폴더 경로가 보이는 칸)을 클릭합니다 → `powershell`이라고 입력하고 **Enter**를 누릅니다.
- **macOS:** **`Cmd + Space`**를 누르고 `Terminal`을 입력한 뒤 **Return**을 누릅니다. 터미널 창이 열리면 `cd `(`cd` 뒤에 띄어쓰기 한 칸!)를 입력하고, 파인더(Finder)의 `hwpx-studio` 폴더를 터미널 창으로 끌어다 놓은 뒤 **Return**을 누릅니다.
- **Linux:** 파일 관리자에서 `hwpx-studio` 폴더를 엽니다 → 빈 공간에서 마우스 오른쪽 버튼 클릭 → **터미널에서 열기** 클릭(또는 `Ctrl + Alt + T`를 누른 뒤 `cd /경로/hwpx-studio` 입력).

> **도움말:** 회색 상자 안에 있는 명령어는 복사해서 터미널(또는 PowerShell) 창에 붙여 넣은 뒤 **Enter**(macOS는 **Return**)를 누르시면 됩니다.

---

## Windows 설치 방법 (Windows 10, 11)

> **한글 글꼴 기본 내장:** Windows 10과 11에는 이미 한글 글꼴(`맑은 고딕`, `바탕`, `굴림`)이 기본으로 들어 있어서 별도로 글꼴을 설치할 필요가 없습니다.

### 방법 A: 가장 빠른 방법 — 이미 빌드된 파일 실행하기 (`yachae-hangul.exe`)

`hwpx-studio` 폴더 안에 이미 빌드된 실행 파일이 들어 있다면 설치 과정 없이 바로 실행할 수 있습니다!

1. **파일 탐색기**에서 **`hwpx-studio`** 폴더를 엽니다.
2. **`target`** 폴더를 열고, 그 안의 **`release`** 폴더(`hwpx-studio\target\release`)를 엽니다.
3. **`yachae-hangul.exe`** 파일을 찾아 **더블클릭**하면 야채한글이 바로 열립니다!

*(선택 사항)* 바탕 화면에 바로 가기 아이콘 만들기: `yachae-hangul.exe`를 마우스 오른쪽 버튼으로 클릭 → (Windows 11인 경우 **더 많은 옵션 표시** 클릭) → **보내기 → 바탕 화면(바로 가기 만들기)**을 누르세요.

만약 `target\release\yachae-hangul.exe` 파일이 보이지 않는다면 아래 **방법 B**를 따라 진행해 주세요.

### 방법 B: 소스 코드에서 직접 빌드하기 (단계별 안내)

#### 1단계: Visual Studio Build Tools 설치 (C++ 연결 도구)

Windows에서 Rust 프로그램을 `.exe` 실행 파일로 만들려면 Microsoft가 무료로 제공하는 C++ 빌드 도구(`link.exe`)가 필요합니다.

1. Microsoft 공식 다운로드 페이지로 이동합니다: **<https://visualstudio.microsoft.com/visual-cpp-build-tools/>**
2. **Build Tools 다운로드** 버튼을 눌러 설치 파일을 내려받고 실행합니다.
3. 설치 창이 열리면 **"C++를 사용한 데스크톱 개발"**(영문 Windows: **"Desktop development with C++"**) 항목에 체크합니다.
4. 오른쪽 아래 **설치** 버튼을 누르고 완료될 때까지 기다립니다.

> **꿀팁:** 2단계의 Rust 설치 파일(`rustup-init.exe`)을 먼저 실행하면, C++ Build Tools가 없는 경우 설치 화면에서 자동으로 설치해 주기도 합니다!

#### 2단계: Rust 설치하기

1. **<https://rustup.rs>** 사이트로 이동해 **`rustup-init.exe`**를 내려받습니다.
2. 내려받은 `rustup-init.exe`를 더블클릭해 실행합니다.
3. 검은 창에 설치 옵션이 나오면 **`1`**을 입력하고 **Enter**를 눌러 기본 설치를 진행합니다.
4. `Rust is installed now. Great!` 문구가 나오면 **Enter**를 눌러 창을 닫습니다.
5. **중요:** 만약 PowerShell 창을 미리 열어 두었다면 **창을 완전히 닫고 새 PowerShell 창을 열어 주세요.** 그래야 Windows가 새로 설치된 `cargo` 명령어를 인식합니다.

#### 3단계: 야채한글 빌드하기

1. `hwpx-studio` 폴더 안에서 **PowerShell**을 엽니다([`hwpx-studio` 폴더에서 터미널 여는 방법](#hwpx-studio-폴더에서-터미널-여는-방법) 참고).
2. 아래 명령어를 붙여 넣고 **Enter**를 누릅니다:

```powershell
cargo build --release
```

3. 빌드가 끝날 때까지 잠시 기다려 주세요. 처음 빌드할 때는 필요한 라이브러리를 내려받고 컴파일하느라 보통 **1~3분** 정도 걸리며, 이는 정상적인 과정입니다. 다음부터는 훨씬 빠르게 끝납니다.

#### 4단계: 야채한글 실행하기

같은 PowerShell 창에서 아래 명령어를 입력해 실행합니다:

```powershell
.\target\release\yachae-hangul.exe
```

또는 **파일 탐색기**에서 `hwpx-studio\target\release` 폴더를 열고 **`yachae-hangul.exe`**를 더블클릭하세요. 바탕 화면에 바로 가기(`마우스 오른쪽 클릭 → 보내기 → 바탕 화면(바로 가기 만들기)`)를 만들어 두면 다음부터는 PowerShell을 열지 않고 아이콘만 눌러 실행할 수 있습니다.

---

## macOS 설치 방법 (Apple Silicon M1-M4 및 Intel)

> **한글 글꼴 기본 내장:** macOS에는 한글 글꼴(`AppleSDGothicNeo`, `AppleMyungjo`, `AppleGothic`)이 기본으로 포함되어 있어 추가 글꼴 설치 없이 바로 한글이 깔끔하게 보입니다.

### 방법 A: 가장 빠른 방법 — 미리 빌드된 Universal `.dmg` 설치 파일 받기 (GitHub)

Apple Silicon(M1–M4)과 Intel Mac 모두에서 동작하는 Universal `.dmg` 설치 파일은 GitHub Actions 워크플로(**`Build macOS DMG Installer`**, [`.github/workflows/macos-dmg.yml`](../.github/workflows/macos-dmg.yml))로 자동 빌드할 수 있습니다:

1. 저장소의 **Releases** 페이지에서 `yachae-hangul-<버전>-macos-universal.dmg` 파일을 내려받습니다(또는 **Actions → Build macOS DMG Installer → Run workflow** 실행 후 아티팩트를 내려받습니다).
2. 내려받은 `.dmg` 파일을 더블클릭해 엽니다.
3. 창 안에 보이는 **`야채한글.app`** 아이콘을 **`Applications`** 폴더 아이콘 위로 끌어다 놓습니다.
4. 디스크 이미지를 추출(Eject)한 뒤 **응용 프로그램**, **런치패드(Launchpad)**, 또는 **스포트라이트(Spotlight)**에서 실행합니다.

> **macOS Gatekeeper 안내 (처음 실행 시):** 처음 열 때 "확인되지 않은 개발자가 배포했기 때문에 열 수 없습니다"라는 보안 안내가 뜬다면, `야채한글.app`을 **마우스 오른쪽 버튼 클릭**(또는 **Control 키를 누른 채 클릭**) → **열기** → 확인 창에서 다시 **열기**를 클릭하세요. (최신 macOS에서는 **시스템 설정 → 개인정보 보호 및 보안** 하단의 **확인 없이 열기** 버튼을 눌러도 됩니다.)

### 방법 B: Mac에서 직접 `.dmg` 또는 `.app` 빌드하기

#### 1단계: 터미널 열기 및 Apple 명령어 라인 도구 설치

1. **`Cmd + Space`**를 눌러 스포트라이트(Spotlight) 검색을 엽니다.
2. **`Terminal`**을 입력하고 **Return**을 눌러 터미널을 엽니다.
3. 아래 명령어를 붙여 넣고 **Return**을 누릅니다:

```bash
xcode-select --install
```

4. 명령어 라인 개발자 도구를 설치할지 묻는 팝업이 뜨면 **설치(Install)**를 누르고 약관에 동의한 뒤 완료될 때까지 기다립니다.
   *(이미 설치되어 있다는 메시지가 나오면 바로 2단계로 넘어가세요.)*

#### 2단계: Rust 설치하기

**터미널**에 아래 명령어를 붙여 넣고 **Return**을 누릅니다:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

1. 설치 방식을 물으면 **`1`**을 입력하고 **Return**을 누릅니다(기본 설치).
2. 설치가 끝나면 현재 터미널에서 Rust를 바로 쓸 수 있도록 아래 명령어를 실행합니다:

```bash
source "$HOME/.cargo/env"
```

*(또는 `Cmd + Q`로 터미널을 완전히 종료했다가 다시 열어도 됩니다.)*

#### 3단계: macOS `.dmg` 설치 파일(또는 `.app` 번들) 만들기

`hwpx-studio`에는 macOS 패키징 스크립트 두 개가 포함되어 있습니다:
- [`scripts/build_macos_dmg.sh`](scripts/build_macos_dmg.sh) — Apple Silicon + Intel 통합(**Universal**) `야채한글.app`을 빌드하고 아이콘과 `Applications` 바로가기가 포함된 **`.dmg`** 설치 파일을 생성합니다.
- [`scripts/build_macos_app.sh`](scripts/build_macos_app.sh) — `야채한글.app` 번들만 빌드합니다(`--universal` 옵션을 주면 통합 바이너리로 빌드됩니다).

`hwpx-studio`의 상위 폴더에서 아래 명령어를 실행합니다(이미 `hwpx-studio` 폴더 안에 있다면 첫 줄 `cd hwpx-studio`는 건너뛰세요):

```bash
cd hwpx-studio
chmod +x scripts/build_macos_app.sh scripts/build_macos_dmg.sh
./scripts/build_macos_dmg.sh
```

Apple Silicon 및 Intel 릴리스 바이너리를 빌드하고 `target/release/yachae-hangul-0.1.0-macos-universal.dmg`를 생성하는 데 약 2~4분 걸립니다. (현재 사용 중인 Mac 아키텍처만 빠르게 빌드하려면 `./scripts/build_macos_dmg.sh --arch native`를 실행하세요.)

#### 4단계: `.dmg`로 설치하고 실행하기

생성된 `.dmg` 설치 파일을 엽니다:

```bash
open "target/release/yachae-hangul-0.1.0-macos-universal.dmg"
```

**`야채한글.app`**을 **`Applications`** 폴더 아이콘으로 끌어다 놓으면 설치가 끝납니다. (또는 `open "target/release/야채한글.app"`으로 바로 실행할 수도 있습니다.)

---

## Linux 설치 방법 (Ubuntu, Debian, Mint, Fedora, Arch)

### 1단계: 필수 GUI 라이브러리와 한글 나눔 글꼴 설치

야채한글을 실행하려면 데스크톱 GUI 라이브러리(GTK3, XCB, XKB, OpenSSL)와 함께, 한글이 네모(`□□□`)로 깨지지 않도록 **한글 나눔 글꼴**을 설치해야 합니다.

> **Linux에서 `fonts-nanum` 설치가 중요한 이유:** [`crates/hwpx-app/src/fonts.rs`](crates/hwpx-app/src/fonts.rs) 파일은 Linux에서 아래 경로의 글꼴을 직접 불러옵니다.
> - `/usr/share/fonts/truetype/nanum/NanumGothic.ttf`
> - `/usr/share/fonts/truetype/nanum/NanumGothicBold.ttf`
> - `/usr/share/fonts/truetype/nanum/NanumMyeongjo.ttf`

터미널(`Ctrl + Alt + T`)을 열고 사용 중인 배포판에 맞는 명령어를 실행하세요.

#### Ubuntu / Debian / Linux Mint

```bash
sudo apt update && sudo apt install -y build-essential pkg-config libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev fonts-nanum
```

#### Fedora

```bash
sudo dnf install -y gcc pkg-config gtk3-devel libxcb-devel libxkbcommon-devel openssl-devel naver-nanum-gothic-fonts naver-nanum-myeongjo-fonts
```

#### Arch Linux / Manjaro

```bash
sudo pacman -S --needed base-devel pkgconf gtk3 libxcb libxkbcommon openssl ttf-nanum
```

#### 나눔 글꼴 폴더 확인하기 (Fedora, Arch 사용자 필독)

Ubuntu/Debian은 나눔 글꼴을 `/usr/share/fonts/truetype/nanum/`에 바로 설치하지만, Fedora나 Arch 등 일부 배포판은 다른 폴더에 저장합니다. 아래 명령어로 확인해 주세요:

```bash
ls /usr/share/fonts/truetype/nanum/
```

만약 폴더가 없거나 `NanumGothic.ttf`, `NanumGothicBold.ttf`, `NanumMyeongjo.ttf` 파일이 보이지 않는다면 아래 명령어로 자동으로 연결(심볼릭 링크)할 수 있습니다:

```bash
sudo mkdir -p /usr/share/fonts/truetype/nanum
for f in NanumGothic.ttf NanumGothicBold.ttf NanumMyeongjo.ttf; do
  SRC=$(find /usr/share/fonts -name "$f" 2>/dev/null | head -n 1)
  [ -n "$SRC" ] && sudo ln -sf "$SRC" "/usr/share/fonts/truetype/nanum/$f"
done
```

### 2단계: Rust 설치하기

터미널에 아래 명령어를 붙여 넣고 **Enter**를 누릅니다:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

1. **`1`**을 입력하고 **Enter**를 눌러 기본 설치를 진행합니다.
2. 설치가 끝나면 현재 터미널에 Rust 환경을 바로 적용합니다:

```bash
source "$HOME/.cargo/env"
```

### 3단계: 야채한글 빌드 및 실행하기

`hwpx-studio`의 상위 폴더에서 아래 명령어를 실행합니다:

```bash
cd hwpx-studio && cargo build --release && ./target/release/yachae-hangul
```

첫 빌드가 끝난 뒤에는 언제든 `hwpx-studio` 폴더 안에서 아래 명령어만으로 빠르게 실행할 수 있습니다:

```bash
./target/release/yachae-hangul
```

---

## 핵심 단축키 모음 (한글 2018 호환)

야채한글은 익숙한 **한컴 한글 2018** 단축키를 그대로 따르므로 별도로 외우지 않아도 편하게 쓸 수 있습니다.

> **macOS 사용자 참고:** 아래 표의 `Ctrl` 대신 **`Cmd (⌘)`**를, `Alt` 대신 **`Option (⌥)`** 키를 사용하세요.

### 파일 및 편집

| 단축키 | 기능 | 설명 |
| :--- | :--- | :--- |
| `Ctrl + N` | 새 문서 | 빈 문서 탭 새로 열기 |
| `Ctrl + O` | 열기 | `.hwpx` 또는 `.hwp` 문서 열기 |
| `Ctrl + S` | 저장 | 현재 문서를 `.hwpx` 파일로 저장 |
| `Ctrl + P` | 인쇄 미리보기 | 인쇄 미리보기 창 열기 |
| `Ctrl + Z` | 되돌리기 | 방금 한 작업 취소 |
| `Ctrl + Y` | 다시 실행 | 취소한 작업 다시 실행 (`Ctrl + Shift + Z`도 가능) |
| `Ctrl + F` / `Ctrl + H` | 찾기 / 바꾸기 | 글자 찾기 및 바꾸기 |
| `Ctrl + Enter` | 쪽 나누기 | 수동으로 다음 쪽 넘기기 |

### 글자 및 문단 서식

| 단축키 | 기능 | 설명 |
| :--- | :--- | :--- |
| `Ctrl + B` | 진하게 | **굵은 글씨** 켜기/끄기 |
| `Ctrl + I` | 기울임 | *기울임꼴* 켜기/끄기 |
| `Ctrl + U` | 밑줄 | 밑줄 켜기/끄기 |
| `Alt + L` | 글자 모양 | 글자 모양 대화 상자(글꼴, 크기, `장평`, 글자색) |
| `Alt + T` | 문단 모양 | 문단 모양 대화 상자(줄 간격, 들여쓰기, 여백) |
| `Alt + C` | 모양 복사 | 한 문단의 서식을 다른 문단에 복사해 적용 |

### 6가지 한글 문단 정렬

| 단축키 | 정렬 방식 | 설명 |
| :--- | :--- | :--- |
| `Ctrl + Shift + M` | 양쪽 정렬 | 양쪽 끝을 깔끔하게 맞춤 (`Ctrl + Shift + J`도 가능) |
| `Ctrl + Shift + L` | 왼쪽 정렬 | 왼쪽 기준으로 정렬 |
| `Ctrl + Shift + C` | 가운데 정렬 | 가운데 기준으로 정렬 |
| `Ctrl + Shift + R` | 오른쪽 정렬 | 오른쪽 기준으로 정렬 |
| `Ctrl + Shift + T` | 배분 정렬 | 글자 사이 간격을 고르게 펼쳐 줄 전체에 맞춤 |
| `Ctrl + Shift + I` | 나눔 정렬 | 어절 단위로 간격을 나누어 양쪽 끝에 맞춤 |

### 표, 용지 설정 및 한글 도구

| 단축키 | 기능 | 설명 |
| :--- | :--- | :--- |
| `F5` | 표 셀 블록 선택 | 표에서 셀 블록 선택 모드 켜기/끄기(방향키로 범위 지정, `Esc`로 종료) |
| `F7` | 편집 용지 | 용지 크기, 여백, 방향 설정 |
| `F8` | 맞춤법 검사 | 한글 맞춤법 및 교정 검사 실행 |
| `F9` | 한자 변환 | 한글을 한자로 변환하는 창 열기 |
| `Ctrl + F3` | 상용구 | 자주 쓰는 문구(상용구) 열기 |
| `Ctrl + F10` | 문자표 | 특수 문자표 열기 |
| `Ctrl + F1` | 리본 접기 / 펴기 | 위쪽 리본 도구 모음을 접거나 펴서 편집 화면 넓히기 |

---

## 선택 사항: 명령줄 도구 (`hwpx-cli`) 사용법

`cargo build --release`를 실행하면 데스크톱 앱과 함께 **`hwpx-cli`**도 자동으로 만들어집니다. 화면을 열지 않고도 터미널에서 한글 문서를 만들거나 검사하고 다른 형식으로 변환할 수 있습니다.

- **Windows 경로:** `.\target\release\hwpx-cli.exe`
- **macOS / Linux 경로:** `./target/release/hwpx-cli`

*(아래 예시는 `./target/release/hwpx-cli` 기준입니다. Windows PowerShell에서는 앞부분을 `.\target\release\hwpx-cli.exe`로 바꿔서 입력해 주세요.)*

### 6가지 하위 명령어 예시

1. **한글 샘플 `.hwpx` 문서 만들기 (`sample`):**
   ```bash
   ./target/release/hwpx-cli sample my_sample.hwpx
   ```
   *(이 폴더에 바로 테스트해 볼 수 있는 [`sample.hwpx`](sample.hwpx) 파일도 기본으로 들어 있습니다.)*

2. **문서 구조, 메타데이터, 글자 수 확인하기 (`inspect`):**
   ```bash
   ./target/release/hwpx-cli inspect sample.hwpx
   ```
   *(표준 `.hwpx`와 구버전 `.hwp` 파일 모두 지원합니다.)*

3. **`.hwpx` 또는 `.hwp`를 마크다운(`.md`)으로 변환하기 (`to-md`):**
   ```bash
   ./target/release/hwpx-cli to-md report.hwpx report.md
   ```
   *(끝에 `report.md`를 생략하면 터미널 화면에 바로 출력됩니다.)*

4. **`.hwpx` 또는 `.hwp`를 HTML(`.html`)로 변환하기 (`to-html`):**
   ```bash
   ./target/release/hwpx-cli to-html report.hwpx report.html
   ```
   *(끝에 `report.html`을 생략하면 터미널 화면에 바로 출력됩니다.)*

5. **마크다운(`.md`) 파일로 `.hwpx` 문서 만들기 (`from-md`):**
   ```bash
   ./target/release/hwpx-cli from-md notes.md notes.hwpx
   ```

6. **구버전 HWP 5.0(`.hwp`) 파일을 표준 KS X 6101(`.hwpx`)로 변환하기 (`hwp-to-hwpx`):**
   ```bash
   ./target/release/hwpx-cli hwp-to-hwpx old_document.hwp new_document.hwpx
   ```

---

## 문제 해결 (초보자 FAQ)

### 1. `'cargo' 용어가 인식되지 않습니다` (Windows) 또는 `cargo: command not found` (macOS / Linux)

Rust를 설치하기 **전에** 열어 둔 터미널 창이라서 아직 `cargo`의 위치를 모르는 상태입니다.
- **Windows:** 열려 있던 PowerShell 창을 완전히 닫고 **새 PowerShell 창**을 열어 다시 시도하세요.
- **macOS / Linux:** `source "$HOME/.cargo/env"`를 실행하거나, 터미널을 완전히 닫았다가 다시 열어 주세요.

### 2. Windows에서 `linker 'link.exe' not found` 오류가 날 때

Microsoft C++ Build Tools가 설치되지 않았거나 C++ 항목이 체크되지 않은 경우입니다.
1. **Visual Studio Installer**를 열거나 <https://visualstudio.microsoft.com/visual-cpp-build-tools/>에서 다시 실행합니다.
2. **수정**을 누른 뒤 **"C++를 사용한 데스크톱 개발"**이 체크되어 있는지 확인하고 **설치/수정**을 진행합니다.
3. 설치가 끝나면 PowerShell을 닫았다가 다시 열고 `cargo build --release`를 실행하세요.

### 3. Windows에서 다시 빌드할 때 `Access is denied (os error 5)` 오류가 날 때

`야채한글` 프로그램이 아직 실행 중이라서 Windows가 `yachae-hangul.exe` 파일을 덮어쓰지 못하는 상황입니다.
1. 열려 있는 **`야채한글` 창을 모두 닫아 주세요.**
2. PowerShell에서 `cargo build --release`를 다시 실행하면 정상적으로 완료됩니다.

### 4. Linux에서 한글이 빈 네모(`□□□`)로 보일 때

`/usr/share/fonts/truetype/nanum/` 경로에서 나눔 글꼴을 찾지 못한 경우입니다.
1. 배포판에 맞는 나눔 글꼴 패키지를 설치했는지 확인하세요(Ubuntu/Debian/Mint: `fonts-nanum`, Fedora: `naver-nanum-gothic-fonts` + `naver-nanum-myeongjo-fonts`, Arch: `ttf-nanum`).
2. 아래 명령어로 글꼴 파일이 실제로 있는지 확인합니다:
   ```bash
   ls -l /usr/share/fonts/truetype/nanum/NanumGothic.ttf
   ```
3. 파일이 보이지 않는다면 위의 [나눔 글꼴 폴더 확인하기](#나눔-글꼴-폴더-확인하기-fedora-arch-사용자-필독) 단계의 심볼릭 링크 명령어를 실행한 뒤 `yachae-hangul`을 다시 시작하세요.

### 5. 최신 버전으로 업데이트하기 및 자체 테스트 실행

`git`으로 프로젝트를 내려받았다면 아래 명령어로 최신 변경 사항을 받아 다시 빌드할 수 있습니다:

```bash
git pull
cargo build --release
```

*(macOS에서는 `./scripts/build_macos_app.sh`를 다시 실행하면 `야채한글.app`도 최신 버전으로 갱신됩니다.)*

문서 읽기/쓰기, HWP 5.0 분석기, 변환기 등 `hwpx-studio`의 모든 핵심 기능이 정상 동작하는지 자체 테스트로 확인하려면 아래 명령어를 실행하세요:

```bash
cargo test --workspace
```

---

## 라이선스

`hwpx-studio`는 **MIT 라이선스**로 배포됩니다.
