// =============================================================================
// 🛠️ Slint UI 빌드 스크립트 (build.rs)
// =============================================================================
// `slint_build::compile`은 `ui/appwindow.slint` 마크업 파일을 읽어
// Rust 코드에서 호출할 수 있는 `AppWindow` 구조체 및 바인딩 코드로 변환해 줍니다.
//
// 💡 [참고 및 문제 해결 이력]:
// 리눅스 C 패키지(`fontconfig-devel`) 의존성 문제는 Cargo.toml의
// `default-features = false` 및 `renderer-femtovg` 순수 Rust 렌더러 지정을 통해 근본 해결되었습니다.

fn main() {
    // ui/appwindow.slint 마크업 파일 컴파일
    slint_build::compile("ui/appwindow.slint").unwrap();
}
