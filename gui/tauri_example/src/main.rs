//! # ⚡ Tauri (Web UI + Rust Backend) 종합 멀티미디어 예제
//!
//! 이 소스 파일은 HTML5 Canvas로 그린 실시간 오디오 파형, 정적 삼각함수 그래프, 
//! 이미지 크롭 UI와 비동기 IPC 명령을 주고받는 Tauri 100% Rust 메인 코드입니다.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// [Rust IPC Command] 프론트엔드에서 카운터 및 사용자 이름을 수신하여 처리 결과를 반환합니다.
#[tauri::command]
fn greet(name: String, count: i32) -> String {
    println!("[Tauri IPC] 프론트엔드 요청 수신 -> 이름: {}, 카운터: {}", name, count);
    
    format!(
        "Rust 백엔드에서 확인했습니다: '{}' 님의 현재 카운터는 {}입니다!",
        name, count
    )
}

/// [Rust IPC Command] 비동기로 오디오 DSP 삼각함수 계산 파형 데이터를 벡터(Vec<f32>) 형태로 반환합니다.
#[tauri::command]
fn get_waveform_data(time: f32, freq: f32, vol: f32) -> Vec<f32> {
    let num_points = 64;
    let mut data = Vec::with_capacity(num_points);
    for i in 0..num_points {
        let t = i as f32 / num_points as f32;
        let val = ((t * freq * 10.0 + time * 5.0).sin().abs() * 0.7 + (t * 20.0 - time * 8.0).cos().abs() * 0.3) * vol;
        data.push(val);
    }
    data
}

fn main() {
    println!("🚀 Tauri 멀티미디어 & 그래프 애플리케이션을 초기화합니다...");

    tauri::Builder::default()
        // 프론트엔드에서 호출 가능한 Rust 비동기 IPC 명령어 핸들러 등록
        .invoke_handler(tauri::generate_handler![greet, get_waveform_data])
        .run(tauri::generate_context!())
        .expect("Tauri 애플리케이션 실행 중 오류가 발생했습니다.");
}
