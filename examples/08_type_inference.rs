// 8. 타입 추론과 명시적 타입 사용 비교

fn main() {
    // === 타입 추론 (Rust가 자동으로 타입 결정) ===
    
    let x = 42;           // i32로 자동 추론됨
    let y: u8 = 255;      // 명시적 타입 지정
    
    println!("=== 타입 추론 예제 ===");
    println!("x의 타입은 i32 (자동 추론)");
    println!("y의 타입은 u8 (명시적)");
    
    // === 숫자 타입들 ===
    let a: i8 = 127;
    let b: i16 = 32_000;
    let c: i32 = 2_147_483_647;
    let d: i64 = 9_223_372_036_854_775_807;
    
    println!("\n=== 숫자 타입 범위 ===");
    println!("i8: {} ~ {}", a, a);
    println!("i16: {} ~ {}", b, b);
    println!("i32: {} ~ {}", c, c);
    println!("i64: {} ~ {}", d, d);
    
    // === 문자열 타입 ===
    let s1 = "Hello";       // &str (문자열 리터럴)
    let s2: String = String::from("Rust");  // String (힙에 저장됨)
    
    println!("\n=== 문자열 타입 ===");
    println!("s1의 타입: &str (리터럴)");
    println!("s2의 타입: String (힙)");
    
    // === bool 타입 ===
    let true_val = true;
    let false_val = false;
    
    println!("\n=== bool 타입 ===");
    println!("true_val: {}", true_val);
    println!("false_val: {}", false_val);
    
    // === 참조 타입과 소유권 ===
    let owned = String::from("소유권 이동");
    let borrowed = &owned;  // &String (불변 참조)
    
    println!("\n=== 참조 타입 ===");
    println!("owned: {}", owned);
    println!("borrowed: {}", borrowed);
}
