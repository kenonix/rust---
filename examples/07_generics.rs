// 7. 제네릭(Generics) - 타입을 매개변수로 받는 함수와 구조체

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
