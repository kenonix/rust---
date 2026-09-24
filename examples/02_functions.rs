// 2. 함수(functions)
// 함수는 이름, 인자, 반환 타입으로 구성됨

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn greet(name: &str) -> String {
    format!("안녕하세요, {}님!", name)
}

fn factorial(n: u64) -> u64 {
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1) // 재귀 호출
    }
}

/// `is_even` 함수: 정수 `n`을 받아 짝수인지 판별하여 불리언(boolean) 값을 반환합니다.
///
/// [상세 문법 구조 설명]
/// 1. `fn is_even`: 함수 이름 지정
/// 2. `(n: i32)`: 매개변수 정의.
///    - `n`: 매개변수 이름.
///    - `i32`: 매개변수 `n`의 타입. 부호 있는 32비트 정수(Integer).
/// 3. `-> bool`: 반환 타입 정의.
///    - 이 함수는 `true` 또는 `false` 중 하나의 값을 반환함.
/// 4. `{ n % 2 == 0 }`: Rust의 표현식 반환 규칙에 따른 함수 본문.
///    - `n % 2`: `n`을 2로 나눈 나머지를 계산 (나머지 연산자 `%`).
///    - `== 0`: 그 나머지가 0과 같은지 비교 (동등 비교 연산자).
///    - 이 비교식의 결과(true 또는 false)가 함수의 반환값이 됨.
///    - Rust의 함수에서는 마지막 표현식 뒤에 세미콜론(`;`)이 없으면 그 값이 자동으로 반환됩니다.
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn main() {
    println!("=== 함수 예제 ===");
    
    let result = add(3, 4);
    println!("3 + 4 = {}", result);
    
    let message = greet("러스트");
    println!("{}", message);
    
    println!("5! = {}", factorial(5));
    
    println!("6은 짝수? {}", is_even(6));
}
