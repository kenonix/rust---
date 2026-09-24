//! # 🦀 순수 Rust GUI 종합 예제 (egui & eframe 기반)
//!
//! 이 프로젝트는 C/C++ 바인딩이나 웹뷰(Electron, Tauri) 없이 100% 순수 Rust로 동작하는
//! 대표적인 GUI 프레임워크인 `egui` (eframe 실행 라이브러리) 사용법을 다룹니다.
//!
//! ---
//!
//! ## 💡 1. Immediate Mode GUI (즉시 실행 모드 GUI)의 핵심 작동 원리
//!
//! 기존의 웹(DOM)이나 전통적인 GUI(Qt, WinForms, Android XML 등)는 **Retained Mode (보존 모드)**를 사용합니다.
//! - **Retained Mode**: 컴포넌트(버튼, 입력창 등)를 객체로 생성해 메모리에 유지하고, 클릭 이벤트 리스너를 따로 등록하여 상태를 변경합니다.
//! - **Immediate Mode (`egui`)**: 매 프레임(보통 초당 60회)마다 화면 전체를 처음부터 끝까지 새로 그립니다.
//!   - `update()` 함수 안에서 코드 순서대로 위젯을 그리며, 동시에 클릭 여부나 입력 상태를 판단합니다.
//!   - 상태(State)가 담긴 변수를 직접 수정하면, 다음 프레임 그리기 작업 시 자동으로 바뀐 값이 화면에 반영됩니다.
//!   - 복잡한 이벤트 버블링, 상태 관리 라이프사이클이 없어 코드가 매우 직관적이고 단순해집니다.
//!
//! ---
//!
//! ## ⚠️ 2. 한글 글자 깨짐 (네모/두부 현상, Tofu) 원인 및 해결 방법
//!
//! ### 원인
//! `egui` 기본 내장 폰트(Ubuntu-Light 등)는 영문 및 기본 라틴 기호만 포함하고 있습니다.
//! 한글(유니코드 `AC00`~`D7A3`) 글리프(글자 형태 데이터)가 없어 화면에 `☐` (네모 상자)로 깨져서 표시됩니다.
//!
//! ### 해결 알고리즘 (`setup_korean_font` 함수)
//! 1. OS(Linux, Windows, macOS) 시스템의 한글 폰트 경로를 순회하며 폰트 파일(`TTF`, `OTF`, `TTC`) 바이너리를 읽어옵니다.
//! 2. `egui::FontDefinitions`에 폰트 데이터(`egui::FontData::from_owned`)를 `korean_font`라는 이름으로 등록합니다.
//! 3. `FontFamily::Proportional`(비례 간격 텍스트) 및 `FontFamily::Monospace`(고정 폭 텍스트) 폰트 목록의 **0번 인덱스(최우선 순위)**에 `korean_font`를 등록합니다.
//! 4. `ctx.set_fonts()`를 호출하여 `egui`가 글자를 그릴 때 한글 폰트를 최우선으로 찾아서 사용하도록 설정합니다.
//!
//! ---
//!
//! ## 🎵 3. 실시간 오디오 파형 & 스펙트럼 애니메이션 그래프 원리
//! - `ctx.request_repaint()`를 통해 초당 60프레임 매끄러운 60 FPS 애니메이션 루프를 수행합니다.
//! - `ui.allocate_painter()`로 할당받은 캔버스 위에서 삼각함수 파형 곡선(`painter.line`)과 하단 스펙트럼 이퀄라이저 막대를 직접 렌더링합니다.
//!
//! ---
//!
//! ## 🖼️ 4. 이미지 텍스처 생성 및 UV 좌표 기반 잘라내기(Cropping) 원리
//! - `egui::ColorImage`를 이용해 메모리 상에서 256x256 체커보드 그래디언트 텍스처를 생성합니다.
//! - 단 1개의 원본 텍스처에서 `egui::Image::new(texture).uv(Rect)`의 UV 좌표 범위를 지정하여 원하는 영역만 잘라서(Crop) 표시합니다.

use eframe::egui;
use std::path::Path;

/// 애플리케이션의 시작점(Entry Point)
fn main() -> eframe::Result<()> {
    // [1단계] GUI 창(Native Window) 생성 옵션 설정
    let options = eframe::NativeOptions {
        // ViewportBuilder를 통해 창 크기, 제목, 창 모서리 모양 등을 설정합니다.
        //
        // ⚠️ [운영체제(OS) 타이틀바 글자 깨짐 주의사항]
        // - 창 내부(CentralPanel)의 한글은 `setup_korean_font`로 egui가 직접 그리므로 정상 출력되지만,
        //   창 상단 '운영체제 타이틀바(Title bar)'의 제목은 OS 창 관리자(Window Manager)가 직접 그립니다.
        // - 따라서 타이틀바에는 영문(예: "Pure Rust GUI Example")을 사용하고, 
        //   앱 내부 헤더(ui.heading)에 한글을 표시하는 것이 가장 안정적인 크로스 플랫폼 관례입니다.
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([680.0, 880.0]) // 창 크기 설정 (너비, 높이)
            .with_title("Pure Rust GUI Example (egui)"), // OS 창 제목
        ..Default::default()
    };

    // [2단계] eframe 루프 실행
    eframe::run_native(
        "Pure Rust GUI App",
        options,
        Box::new(|cc| {
            // cc (CreationContext): 폰트 및 테마 설정
            setup_korean_font(&cc.egui_ctx);
            Box::new(GuiApp::default())
        }),
    )
}

/// OS별 한글 폰트를 찾아 egui 컨텍스트에 등록하는 함수
fn setup_korean_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let font_candidates = [
        // Linux (Fedora, RHEL, Ubuntu, Debian, Arch 등)
        "/usr/share/fonts/google-noto-sans-cjk-vf-fonts/NotoSansCJK-VF.ttc",
        "/usr/share/fonts/google-noto-sans-mono-cjk-vf-fonts/NotoSansMonoCJK-VF.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
        "/usr/share/fonts/naver-nanum/NanumGothic.ttf",
        
        // Windows
        "C:\\Windows\\Fonts\\malgun.ttf", // 맑은 고딕
        "C:\\Windows\\Fonts\\gulim.ttc",  // 굴림

        // macOS
        "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
        "/Library/Fonts/AppleGothic.ttf",
    ];

    let mut loaded = false;

    for path_str in font_candidates {
        let path = Path::new(path_str);
        if path.exists() {
            if let Ok(font_bytes) = std::fs::read(path) {
                // 1. 읽어온 폰트 파일의 바이트 데이터를 "korean_font" 키 이름으로 추가
                fonts.font_data.insert(
                    "korean_font".to_owned(),
                    egui::FontData::from_owned(font_bytes),
                );

                // 2. 비례 간격 폰트 패밀리(Proportional)의 최우선(0번 위치)으로 등록
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "korean_font".to_owned());

                // 3. 고정 폭 폰트 패밀리(Monospace - 코드 및 수치용)에도 한글 폰트 추가
                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .push("korean_font".to_owned());

                // 4. 변경된 폰트 정의를 egui 컨텍스트에 적용
                ctx.set_fonts(fonts);
                println!("✅ 성공적으로 한글 폰트를 로드하여 적용했습니다: {}", path_str);
                loaded = true;
                break;
            }
        }
    }

    if !loaded {
        eprintln!("⚠️ 시스템에서 한글 폰트 파일을 찾지 못했습니다.");
    }
}

/// GUI 애플리케이션의 내부 상태(State) 데이터를 저장하는 구조체
struct GuiApp {
    /// 텍스트 입력창과 연결되는 이름 필드
    name: String,
    /// 나이 조절 슬라이더와 연결되는 숫자 필드
    age: u32,
    /// 카운터 버튼 조작에 따라 증감하는 숫자 필드
    count: i32,
    /// 체크박스 토글 상태 (true: 켜짐, false: 꺼짐)
    is_checked: bool,
    /// RGB 컬러 피커와 연결되는 3차원 실수 배열 [R, G, B]
    color: [f32; 3],

    /// [실시간 파형] 파형 애니메이션 시간 축
    time: f32,
    /// [실시간 파형] 오디오 주파수 (Frequency)
    audio_freq: f32,
    /// [실시간 파형] 오디오 볼륨 / 진폭 (Amplitude)
    audio_volume: f32,

    /// [이미지 크롭] 메모리에 생성된 동적 텍스처 핸들
    texture: Option<egui::TextureHandle>,
}

/// Default 트레이트 구현: 기본 초기 상태값 설정
impl Default for GuiApp {
    fn default() -> Self {
        Self {
            name: "Rust 개발자".to_string(),
            age: 25,
            count: 0,
            is_checked: true,
            color: [0.3, 0.6, 0.9],

            time: 0.0,
            audio_freq: 2.5,
            audio_volume: 0.8,

            texture: None,
        }
    }
}

/// 테스트용 알고리즘 이미지(256x256 체커보드 & 색상 그라데이션)를 메모리 상에서 생성하는 함수
fn generate_sample_image() -> egui::ColorImage {
    let width = 256;
    let height = 256;
    let mut pixels = Vec::with_capacity(width * height * 4);

    for y in 0..height {
        for x in 0..width {
            let u = x as f32 / width as f32;
            let v = y as f32 / height as f32;
            
            // 격자 무늬(체커보드) + 색상 그라데이션 계산
            let checker = ((x / 16) + (y / 16)) % 2 == 0;
            
            let r = if checker { (u * 255.0) as u8 } else { ((1.0 - u) * 200.0) as u8 };
            let g = (v * 255.0) as u8;
            let b = (255.0 - (u * v * 255.0)) as u8;
            let a = 255;

            pixels.push(r);
            pixels.push(g);
            pixels.push(b);
            pixels.push(a);
        }
    }

    egui::ColorImage::from_rgba_unmultiplied([width, height], &pixels)
}

/// eframe::App 트레이트 구현: 매 프레임마다 호출되는 update 메소드
impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // [파형 애니메이션] 매 프레임 마다 시간을 증가시키고 지속적으로 화면을 다시 그리도록 요청 (60 FPS)
        self.time += ctx.input(|i| i.stable_dt);
        ctx.request_repaint();

        // [이미지 로드] 최초 1회 텍스처를 메모리에 생성
        let texture: &egui::TextureHandle = &*self.texture.get_or_insert_with(|| {
            ctx.load_texture(
                "sample_pattern_image",
                generate_sample_image(),
                egui::TextureOptions::default(),
            )
        });

        // 스크롤이 가능한 영역 생성 (CentralPanel 내부 ScrollArea)
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                
                // -------------------------------------------------------------
                // [헤더 영역] 제목 및 설명 텍스트 표시
                // -------------------------------------------------------------
                ui.heading("🦀 순수 Rust GUI 종합 멀티미디어 예제");
                ui.label("기본 위젯, 움직이는 오디오 파형 그래프, 이미지 잘라내기(Cropping)");
                ui.separator();

                // -------------------------------------------------------------
                // [섹션 1~4] 기본 입력 위젯 및 상태 출력
                // -------------------------------------------------------------
                ui.collapsing("1~4. 기본 위젯 및 상태 확인 (클릭하여 열기/접기)", |ui| {
                    ui.label("1. 사용자 정보 입력");
                    ui.horizontal(|ui| {
                        ui.label("이름: ");
                        ui.text_edit_singleline(&mut self.name);
                    });
                    ui.add(egui::Slider::new(&mut self.age, 0..=100).text("세 (나이)"));

                    ui.add_space(5.0);
                    ui.label("2. 카운터 예제 (클릭 이벤트)");
                    ui.horizontal(|ui| {
                        if ui.button("➖ 감소").clicked() { self.count -= 1; }
                        ui.label(format!("현재 값: {}", self.count));
                        if ui.button("➕ 증가").clicked() { self.count += 1; }
                        if ui.button("🔄 리셋").clicked() { self.count = 0; }
                    });

                    ui.add_space(5.0);
                    ui.label("3. 기타 위젯");
                    ui.checkbox(&mut self.is_checked, "상태 옵션 활성화");
                    ui.horizontal(|ui| {
                        ui.label("선택한 색상: ");
                        ui.color_edit_button_rgb(&mut self.color);
                    });

                    ui.add_space(5.0);
                    ui.label("4. 결과 실시간 반영");
                    ui.group(|ui| {
                        ui.label(format!("👋 안녕하세요, {} 님! ({}세)", self.name, self.age));
                        ui.label(format!("🔢 카운터 상태: {}", self.count));
                        ui.label(format!("✅ 체크박스 상태: {}", if self.is_checked { "켜짐" } else { "꺼짐" }));
                    });
                });

                ui.add_space(10.0);
                ui.separator();

                // -------------------------------------------------------------
                // [섹션 5] 움직이는 스피커/오디오 파형 그래프 (Audio Waveform & Equalizer)
                // -------------------------------------------------------------
                ui.heading("5. 🎵 실시간 오디오 파형 & 스펙트럼 그래프");
                ui.label("시간(Time)에 따라 파형과 이퀄라이저 막대가 움직이는 60 FPS 실시간 캔버스입니다.");

                // 컨트롤 슬라이더
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut self.audio_freq, 0.5..=10.0).text("주파수(Hz)"));
                    ui.add(egui::Slider::new(&mut self.audio_volume, 0.1..=1.5).text("볼륨/진폭"));
                });

                // 커스텀 페인터 캔버스 할당 (가로 전체, 세로 160px)
                let (response, painter) = ui.allocate_painter(
                    egui::vec2(ui.available_width(), 160.0),
                    egui::Sense::hover(),
                );
                let rect = response.rect;

                // 1. 캔버스 배경 (어두운 모니터 스타일)
                painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(10, 15, 25));
                painter.rect_stroke(rect, 8.0, egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(30, 60, 90)));

                // 2. 모니터 격자선(Grid) 렌더링
                let grid_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(20, 35, 55));
                for i in 1..4 {
                    let y = rect.min.y + rect.height() * (i as f32 / 4.0);
                    painter.line_segment([egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)], grid_stroke);
                }
                for i in 1..10 {
                    let x = rect.min.x + rect.width() * (i as f32 / 10.0);
                    painter.line_segment([egui::pos2(x, rect.min.y), egui::pos2(x, rect.max.y)], grid_stroke);
                }

                // 3. 하단 스펙트럼 이퀄라이저 막대(Spectrum Bars) 그리기
                let num_bars = 36;
                let bar_width = (rect.width() - 20.0) / num_bars as f32;
                for i in 0..num_bars {
                    let t = i as f32 / num_bars as f32;
                    let h_factor = ((t * self.audio_freq * 8.0 + self.time * 5.0).sin().abs() * 0.6 
                                  + (t * 12.0 - self.time * 8.0).cos().abs() * 0.4) * self.audio_volume;
                    let bar_h = h_factor * (rect.height() * 0.6);

                    let x = rect.min.x + 10.0 + i as f32 * bar_width;
                    let bar_rect = egui::Rect::from_min_max(
                        egui::pos2(x + 1.0, rect.max.y - 6.0 - bar_h),
                        egui::pos2(x + bar_width - 1.0, rect.max.y - 6.0),
                    );

                    let color = egui::Color32::from_rgb(
                        ((t * 200.0 + self.time * 50.0) as u8) % 255,
                        180,
                        (255.0 - t * 200.0) as u8,
                    );
                    painter.rect_filled(bar_rect, 2.0, color);
                }

                // 4. 실시간 오디오 파형 곡선(Waveform Curve) 계산 및 렌더링
                let center_y = rect.center().y;
                let amp = (rect.height() * 0.35) * self.audio_volume;
                let num_points = 250;
                let mut points = Vec::with_capacity(num_points);

                for i in 0..num_points {
                    let t = i as f32 / (num_points - 1) as f32;
                    let x = rect.min.x + t * rect.width();

                    let w1 = (t * self.audio_freq * 12.0 - self.time * 6.0).sin();
                    let w2 = (t * self.audio_freq * 24.0 + self.time * 10.0).cos() * 0.3;
                    let y = center_y + (w1 + w2) * amp;

                    points.push(egui::pos2(x, y));
                }

                // 발광 파형 라인 렌더링 (포인트 쌍 연결)
                let glow_stroke = egui::Stroke::new(4.0_f32, egui::Color32::from_rgba_unmultiplied(0, 255, 200, 100));
                let core_stroke = egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(180, 255, 240));

                for window in points.windows(2) {
                    painter.line_segment([window[0], window[1]], glow_stroke);
                    painter.line_segment([window[0], window[1]], core_stroke);
                }

                ui.add_space(15.0);
                ui.separator();

                // -------------------------------------------------------------
                // [섹션 6] 1개 사진으로 다양한 크기 및 영역 잘라내기 (Image Cropping & Scaling)
                // -------------------------------------------------------------
                ui.heading("6. 🖼️ 사진 1개로 다양한 크기 & 영역 잘라내기 (Crop & Scale)");
                ui.label("하나의 원본 텍스처(256x256)를 UV 좌표를 조절하여 다양한 크기와 영역으로 잘라서 출력합니다.");

                ui.add_space(5.0);

                // 가로로 다양한 자르기 모드 비교 출력
                ui.horizontal(|ui| {
                    // [1] 원본 전체 (Full Image)
                    ui.vertical(|ui| {
                        ui.label("1) 원본 전체 (120x120)");
                        ui.add(
                            egui::Image::new(texture)
                                .fit_to_exact_size(egui::vec2(120.0, 120.0))
                                .rounding(6.0)
                        );
                    });

                    ui.add_space(10.0);

                    // [2] 중앙 50% 크롭 (Crop Center)
                    ui.vertical(|ui| {
                        ui.label("2) 중앙 50% 크롭");
                        ui.add(
                            egui::Image::new(texture)
                                .uv(egui::Rect::from_min_max(egui::pos2(0.25, 0.25), egui::pos2(0.75, 0.75)))
                                .fit_to_exact_size(egui::vec2(120.0, 120.0))
                                .rounding(6.0)
                        );
                    });

                    ui.add_space(10.0);

                    // [3] 좌상단 50% 크롭 (Crop Top-Left)
                    ui.vertical(|ui| {
                        ui.label("3) 좌상단 크롭");
                        ui.add(
                            egui::Image::new(texture)
                                .uv(egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(0.5, 0.5)))
                                .fit_to_exact_size(egui::vec2(120.0, 120.0))
                                .rounding(6.0)
                        );
                    });

                    ui.add_space(10.0);

                    // [4] 우하단 50% 크롭 (Crop Bottom-Right)
                    ui.vertical(|ui| {
                        ui.label("4) 우하단 크롭");
                        ui.add(
                            egui::Image::new(texture)
                                .uv(egui::Rect::from_min_max(egui::pos2(0.5, 0.5), egui::pos2(1.0, 1.0)))
                                .fit_to_exact_size(egui::vec2(120.0, 120.0))
                                .rounding(6.0)
                        );
                    });
                });

                ui.add_space(10.0);

                // 추가: 크기 변형 (와이드 배너 & 둥근 원형 프로필)
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label("5) 와이드 배너 형태 (280x60)");
                        ui.add(
                            egui::Image::new(texture)
                                .uv(egui::Rect::from_min_max(egui::pos2(0.0, 0.3), egui::pos2(1.0, 0.7)))
                                .fit_to_exact_size(egui::vec2(280.0, 60.0))
                                .rounding(8.0)
                        );
                    });

                    ui.add_space(15.0);

                    ui.vertical(|ui| {
                        ui.label("6) 원형 프로필 (60x60)");
                        ui.add(
                            egui::Image::new(texture)
                                .fit_to_exact_size(egui::vec2(60.0, 60.0))
                                .rounding(30.0)
                        );
                    });
                });

                ui.add_space(20.0);
            });
        });
    }
}
