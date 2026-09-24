// 7. 제네릭(Generics) - 타입을 매개변수로 받는 함수와 구조체

/// `swap` 함수: 동일한 타입 `T`의 두 값 `a`, `b`를 받아 순서를 바꾼 튜플 `(b, a)`로 반환합니다.
///
/// [상세 문법 구조 설명]
/// 1. `fn swap`: 함수 이름 지정
/// 2. `<T>`: 제네릭(Generic) 타입 매개변수. 특정 타입에 얽매이지 않고 다양한 타입을 처리할 수 있도록 함.
/// 3. `: std::fmt::Display`: 트레이트 바운드(Trait Bound, 타입 제약).
///    - 타입 `T`는 반드시 화면 출력(`print!`, `println!` 등)이 가능한 `std::fmt::Display` 트레이트를 구현한 타입이어야 함.
/// 4. `(a: T, b: T)`: 매개변수 `a`와 `b`는 반드시 서로 동일한 타입 `T`여야 함.
/// 5. `-> (T, T)`: 반환 타입으로 타입 `T` 두 개로 이루어진 튜플 `(T, T)`을 지정.
/// 6. `{ (b, a) }`: Rust의 표현식 반환 규칙에 따라 세미콜론 없이 `(b, a)` 튜플을 리턴함.
fn swap<T: std::fmt::Display>(a: T, b: T) -> (T, T) {
    (b, a)
}

struct GenericContainer<T> {
    value: T,
}

impl<T: std::fmt::Display> GenericContainer<T> {
    fn new(value: T) -> Self {
        GenericContainer { value }
    }

    fn display(&self) -> String {
        format!("GenericContainer({})", self.value)
    }
}

fn main() {
    println!("=== 제네릭 예제 ===");

    // 숫자 타입으로 사용
    let (a, b) = swap(3, 5);
    println!("swap(3, 5): ({}, {})", a, b);

    // 문자열 타입으로 사용
    let greeting = GenericContainer::new("Hello Rust!".to_string());
    println!("greeting: {}", greeting.display());

    // 제네릭은 타입 추론을 통해 자동으로 타입이 결정됨!
    println!("\n=== 타입 시스템 요약 ===");
    println!("✅ 소유권(Ownership)");
    println!("✅ 참조(Borrowing)");
    println!("✅ 구조체(struct) & 열거형(enum)");
    println!("✅ 제네릭(Generics)");
    println!("✅ 에러 처리(Result/Option)");
    println!("✅ 조건문 및 패턴 매칭(match)");
    println!("✅ 함수(functions)");
    println!("✅ 변수와 타입(variables & types)");
}
