// 5. 에러 처리(Error Handling) - Result과 Option
// Rust는 에러를 무시하지 않고, 반드시 처리하도록 강제합니다

use std::f64::consts::PI;

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("제로로 나누기 불가!".to_string())
    } else {
        Ok(a / b)
    }
}

fn parse_int(s: &str) -> Option<i32> {
    s.parse().ok() // 성공하면 Some, 실패하면 None
}

fn main() {
    println!("=== 에러 처리 예제 ===");
    
    // Result 사용
    let result = divide(10.0, 3.0);
    match result {
        Ok(val) => println!("10 / 3 = {}", val),
        Err(e) => println!("에러: {}", e),
    }
    
    let error_result = divide(10.0, 0.0);
    match error_result {
        Ok(val) => println!("결과: {}", val),
        Err(e) => println!("예상한 에러 발생! {}", e),
    }
    
    // Result::map과 unwrap_or_default
    let safe_divide = divide(10.0, 2.0);
    let value = safe_divide.unwrap_or_default();
    println!("safe_divide 결과: {} (unwrap_or_default 사용)", value);
    
    // Option 사용
    let some_num = parse_int("42");
    match some_num {
        Some(n) => println!("parseInt(\"42\") = {}", n),
        None => println!("parseInt 실패"),
    }
    
    let none_num = parse_int("abc");
    match none_num {
        Some(n) => println!("결과: {}", n),
        None => println!("예상한 에러 발생!"),
    }
    
    // unwrap_or 사용
    let safe_parse = parse_int("100").unwrap_or(0);
    println!("safe_parse 결과: {} (unwrap_or 사용)", safe_parse);
}
