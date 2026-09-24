# 🎨 Slint UI Rust 예제 (XAML / QML 스타일)

이 디렉토리는 C# WPF의 XAML이나 Qt의 QML처럼 **UI 마크업 파일(`.slint`)과 Rust 백엔드 로직을 분리**하여 개발하는 **Slint UI** 예제 프로젝트입니다.

---

## 🌟 주요 특징

1. **전용 마크업 언어 (`ui/appwindow.slint`)**:
   * UI 구조, 색상, 스택 레이아웃, 애니메이션을 XAML 스타일의 `.slint` 파일에서 정의합니다.
2. **VS Code Live Preview (WYSIWYG)**:
   * VS Code에서 `Slint` 확장 프로그램을 설치하면 `.slint` 파일을 수정할 때 실시간 화면이 미리보기 창에 보입니다.
3. **양방향 바인딩 (`<=>`)**:
   * 입력 필드(`LineEdit`), 슬라이더(`Slider`) 등의 값이 Rust 코드 작성 없이도 마크업 상에서 자동으로 대입됩니다.
4. **Rust 이벤트 콜백 (`on_...`)**:
   * 버튼 클릭 등의 사용자 동작을 Rust 백엔드에서 비동기/콜백으로 받아 처리합니다.

---

## 🛠️ 문제 해결 이력 (Troubleshooting)

### 1. 현상 및 1차 문제 (C 헤더 미설치로 인한 panic)
* **문제**: 리눅스 환경에서 Slint 기본 설정으로 컴파일 시 `yeslogic-fontconfig-sys`가 C 패키지(`fontconfig-devel` / `libfontconfig1-dev`)를 `pkg-config`로 찾으려다 패키지가 없어 빌드 에러(`exit status 101`) 발생.

### 2. 2차 시도 및 문제 (환경변수 동적 로드 시도 시 심볼 불일치)
* **문제**: `RUST_FONTCONFIG_DLOPEN=1` 환경변수로 C 바인딩 체크를 우회하려 했으나, Slint 내부 폰트 파서(`fontique`)와의 C 심볼 미정의 오류(`E0432 unresolved imports FcCharSetAddChar...`)가 발생함.

### 3. 근본적인 최종 해결책 (Pure Rust `renderer-femtovg` 지정)
* **해결**: C/System 패키지 의존성을 완전히 제거하기 위해 `Cargo.toml`에서 `default-features = false`로 지정하고 100% 순수 Rust 벡터 그래픽 렌더러인 `renderer-femtovg` 및 `backend-winit` 옵션을 설정함.
* **결과**: 리눅스 C 개발 라이브러리 설치 없이도 순수 Rust 환경에서 완벽하게 빌드 및 실행됨.

---

## 🚀 실행 방법

```bash
cd gui/slint_example
cargo run
```
