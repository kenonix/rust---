# ⚡ Tauri Rust GUI 예제 (Web UI + Rust IPC)

이 디렉토리는 **Figma, HTML/CSS/JS 및 웹 디자이너 도구를 활용한 WYSIWYG 개발 방식**의 대표 주자인 **Tauri** 예제 프로젝트입니다.

---

## 🌟 주요 특징

1. **WYSIWYG 및 HTML/CSS/JS 디자이너 활용**:
   * UI를 `ui/index.html`, `ui/style.css`에서 구성하므로 Figma 디자인이나 웹 에디터를 활용해 손쉽게 자유로운 UI를 그릴 수 있습니다.
2. **Rust 비동기 IPC (`invoke`)**:
   * JS에서 `window.__TAURI__.invoke('greet', { name, count })`를 호출하여 Rust의 `#[tauri::command]` 함수를 호출합니다.
3. **가벼운 리소스 점유**:
   * Electron과 달리 OS 내장 Webview를 사용하여 메모리 및 바이너리 용량이 매우 작습니다.

---

## 🚀 실행 방법

```bash
cd gui/tauri_example
cargo run
```
