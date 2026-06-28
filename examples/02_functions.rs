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
