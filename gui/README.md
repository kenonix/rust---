# 🦀 Rust GUI 프레임워크 3대 멀티미디어 & 그래프 예제 모음집

이 디렉토리는 Rust에서 사용되는 대표적인 **3가지 GUI 개발 패러다임**에 맞춰 각각 완성된 멀티미디어(움직이는 그래프, 정적 그래프, 이미지 크롭/스케일) 프로젝트로 구성되어 있습니다.

---

## 📁 프레임워크별 구현 기능 요약

### 1. 🖥️ `egui` (Immediate Mode GUI) — [`src/main.rs`](file:///home/kenonix/gits/rust%20%EC%97%B0%EC%8A%B5/gui/src/main.rs)
* **정적 그래프**: 삼각함수 곡선 및 격자 그리드 렌더링
* **움직이는 그래프**: 초당 60프레임 오디오 발광 파형 & 이퀄라이저 막대 애니메이션
* **사진 크롭**: 1개 메모리 텍스처를 UV 좌표 조절로 원본, 중앙, 좌상단, 우하단 잘라내기
* **실행**: `cd gui && cargo run`

### 2. 🎨 `Slint UI` (XAML/QML 마크업 + WYSIWYG) — [`slint_example/`](file:///home/kenonix/gits/rust%20%EC%97%B0%EC%8A%B5/gui/slint_example)
* **정적 그래프**: XAML 마크업 기반 함수 막대 그래프 시각화
* **움직이는 그래프**: Rust 60 FPS `Timer` 기반 오디오 주파수/볼륨 실시간 스펙트럼 애니메이션
* **사진 크롭**: Rust에서 동적 RGBA 텍스처를 생성하여 Slint `Image`로 전달 (Fill, Contain, Cover, Wide 모드)
* **실행**: `cd gui/slint_example && cargo run`

### 3. ⚡ `Tauri` (Web UI + Rust IPC) — [`tauri_example/`](file:///home/kenonix/gits/rust%20%EC%97%B0%EC%8A%B5/gui/tauri_example)
* **정적 그래프**: HTML5 Canvas 2D 정적 네온 삼각함수 곡선 렌더링
* **움직이는 그래프**: `requestAnimationFrame` 60 FPS 실시간 오디오 발광 파형 & 스펙트럼 이퀄라이저 + Rust IPC 데이터 연동
* **사진 크롭**: 256x256 텍스처 1개로 원본, 중앙, 좌상단, 우하단, 원형, 와이드 배너 6종 잘라내기 표기
* **실행**: `cd gui/tauri_example && cargo run`
