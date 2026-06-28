// 1. 변수와 타입
// Rust는 타입 추론이 가능하지만, 명시적 타입을 쓰는 게 좋아요

fn main() {
    // 숫자 타입들
    let x = 42;          // i32 (자동 추론)
    let y: u8 = 255;     // 명시적 타입 지정
    
    println!("x = {}, y = {}", x, y);
    
    // 문자열
    let name = "러스트";
    let greeting = format!("안녕하세요, {}!", name);
    println!("{}", greeting);
    
    // bool (부울)
    let is_rust_fun = true;
    let is_python_better = false;
    println!("Rust가 재미있나요? {}", is_rust_fun);
    
    // 문자열 인터폴레이션
    println!(
        "{} + {} = {}",
        x, y, x.wrapping_add(y)
    );
}
