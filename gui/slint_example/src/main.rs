//! # 🦀 Slint UI 멀티미디어 & 그래프 종합 예제 (Rust 백엔드)
//!
//! 이 파일은 Slint UI의 XAML 마크업과 연동하여
//! 1) 60 FPS 오디오 파형 애니메이션 (첨점 없는 매끄러운 Cubic Bezier 곡선 갱신),
//! 2) 동적 RGBA 비트맵 텍스처 생성 (사진 크롭/스케일용),
//! 3) 이벤트를 처리하는 Rust 백엔드 코드입니다.
//!
//! ---
//!
//! ## 🛠️ 문제 발생 원인 및 해결 내역 (Troubleshooting History)
//!
//! ### 1. C 패키지 미설치로 인한 빌드 패닉
//! - **원인**: Slint 기본 설정 시 `yeslogic-fontconfig-sys`가 C 라이브러리를 `pkg-config`로 찾지 못함.
//! - **해결**: `Cargo.toml`에서 `default-features = false` 및 `renderer-femtovg` 순수 Rust 렌더러 사용.
//!
//! ### 2. Slint 마크업 요소 속성 에러 (`Rectangle vertical-alignment`)
//! - **원인**: `appwindow.slint`에서 `Rectangle`에 `vertical-alignment: bottom`을 사용하여 컴파일 패닉(`exit status 101`) 발생 (`vertical-alignment`는 `Text` 전용 속성).
//! - **해결**: `y: parent.height - self.height` 수식 계산을 적용하여 막대 그래프를 부모 캔버스 바닥에 완벽히 정렬함.
//!
//! ### 3. SharedPixelBuffer 메소드명 에러 (`make_slice_mut`)
//! - **원인**: `SharedPixelBuffer`에서 가변 픽셀 슬라이스를 얻는 메소드로 `make_slice_mut()`를 호출하여 `E0599` 컴파일 에러 발생.
//! - **해결**: Slint 1.17 표준 API인 `.make_mut_slice()`로 수정함.
//!
//! ### 4. 60 FPS 꺾임/첨점 없는 부드러운 곡선(Cubic Bezier) 파형 애니메이션 구현
//! - **원인**: 직선(`L x y`) 연결 방식 사용 시 피크(Peak) 지점에서 뾰족한 첨점이 발생하는 현상.
//! - **해결**: 캣물-롬(Catmull-Rom) 보간 알고리즘을 큐빅 베지어 커브(`C cx1 cy1, cx2 cy2, x y`) 커맨드로 변환하여 실시간으로 생성함으로써 100% 매끄러운 파형 곡선을 구현함.

slint::include_modules!();

use slint::{ModelRc, SharedPixelBuffer, VecModel};
use std::fmt::Write as _;
use std::rc::Rc;

fn main() -> Result<(), slint::PlatformError> {
    // 1. Slint UI 인스턴스 생성
    let ui = AppWindow::new()?;

    // 2. [사진 1개 텍스처 생성]: 128x128 RGBA 그라데이션 및 그리드 패턴 생성
    let img_width = 128;
    let img_height = 128;
    let mut pixel_buffer = SharedPixelBuffer::<slint::Rgba8Pixel>::new(img_width, img_height);
    {
        // Slint 1.17 SharedPixelBuffer 가변 슬라이스는 make_mut_slice() 사용
        let pixels = pixel_buffer.make_mut_slice();
        for y in 0..img_height {
            for x in 0..img_width {
                let idx = (y * img_width + x) as usize;
                let r = (x * 2) as u8;
                let g = (y * 2) as u8;
                let b = (255 - x) as u8;
                let border = if x == 0 || y == 0 || x == img_width - 1 || y == img_height - 1 || x == y {
                    255
                } else {
                    0
                };
                pixels[idx] = slint::Rgba8Pixel::new(r.saturating_add(border), g, b, 255);
            }
        }
    }
    ui.set_sample_image(slint::Image::from_rgba8(pixel_buffer));

    // 3. [60 FPS 애니메이션 타이머]: 실시간 움직이는 첨점 없는 부드러운 파형 (큐빅 베지어)
    let timer = slint::Timer::default();
    let ui_handle = ui.as_weak();
    let start_time = std::time::Instant::now(); // mut 경고 제거

    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(16), // 약 60 FPS
        move || {
            if let Some(ui) = ui_handle.upgrade() {
                let elapsed_sec = start_time.elapsed().as_secs_f32();
                ui.set_time_sec(elapsed_sec);

                let freq = ui.get_audio_freq();
                let vol = ui.get_audio_vol();

                // A) 16개 스펙트럼 이퀄라이저 막대 높이 계산
                let num_bars = 16;
                let mut bar_values = Vec::with_capacity(num_bars);
                for i in 0..num_bars {
                    let t = i as f32 / num_bars as f32;
                    let wave1 = (t * freq * 8.0 + elapsed_sec * 5.0).sin().abs() * 0.6;
                    let wave2 = (t * 12.0 - elapsed_sec * 8.0).cos().abs() * 0.4;
                    let h = (wave1 + wave2) * vol;
                    bar_values.push(h.clamp(0.05, 1.0));
                }
                let model: Rc<VecModel<f32>> = Rc::new(VecModel::from(bar_values));
                ui.set_bar_heights(ModelRc::from(model));

                // -------------------------------------------------------------
                // B) 💡 [60 FPS 첨점 없는 100% 실시간 매끄러운 큐빅 베지어 곡선 생성]
                // -------------------------------------------------------------
                let canvas_w = 600.0;
                let canvas_h = 150.0;
                let center_y = canvas_h / 2.0;
                let num_points = 45;

                // 1) 45개 파형 노드 점 생성
                let mut points = Vec::with_capacity(num_points);
                for i in 0..num_points {
                    let t = i as f32 / (num_points - 1) as f32;
                    let x = t * canvas_w;
                    let w1 = (t * freq * 8.0 - elapsed_sec * 6.0).sin();
                    let w2 = (t * freq * 16.0 + elapsed_sec * 10.0).cos() * 0.25;
                    let y = center_y + (w1 + w2) * (canvas_h * 0.32) * vol;
                    points.push((x, y));
                }

                // 2) 캣물-롬(Catmull-Rom) Spline 보간으로 큐빅 베지어 조종점(Control Points) 계산
                let mut path_str = String::with_capacity(1024);
                let _ = write!(path_str, "M {:.1} {:.1}", points[0].0, points[0].1);

                let tension = 0.25; // 장력 조절로 첨점 없는 극강의 매끄러움 확보
                for i in 0..(num_points - 1) {
                    let p0 = if i > 0 { points[i - 1] } else { points[i] };
                    let p1 = points[i];
                    let p2 = points[i + 1];
                    let p3 = if i + 2 < num_points { points[i + 2] } else { p2 };

                    let cp1_x = p1.0 + (p2.0 - p0.0) * tension;
                    let cp1_y = p1.1 + (p2.1 - p0.1) * tension;
                    let cp2_x = p2.0 - (p3.0 - p1.0) * tension;
                    let cp2_y = p2.1 - (p3.1 - p1.1) * tension;

                    let _ = write!(
                        path_str,
                        " C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
                        cp1_x, cp1_y, cp2_x, cp2_y, p2.0, p2.1
                    );
                }

                // 실시간 생성된 부드러운 곡선 경로를 Slint UI 속성에 전달
                ui.set_wave_path_string(path_str.into());
            }
        },
    );

    // 4. [카운터 콜백 처리]
    let ui_handle = ui.as_weak();
    ui.on_increment_count(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_count(ui.get_count() + 1);
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_decrement_count(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_count(ui.get_count() - 1);
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_reset_count(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_count(0);
        }
    });

    println!("🚀 Slint UI 매끄러운 곡선 그래프 애플리케이션을 실행합니다...");

    // 5. Slint 이벤트 루프 실행
    ui.run()
}
