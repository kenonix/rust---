// 3. 조건문과 패턴 매칭(pattern matching)
// Rust는 if, match, loop를 제공합니다

fn main() {
    // if 표현식 (if expression)
    let num = 42;
    
    let result = if num > 50 {
        "큰 수"
    } else if num > 10 {
        "중간 수"
    } else {
        "작은 수"
    };
    println!("{}: {}", num, result);
    
    // match (패턴 매칭) - Rust의 핵심 기능!
    let value = 10;
    match value {
        x if x > 50 => println!("{}\u{2190} 큰 수", x),
        x if x > 10 => println!("{}\u{2190} 중간 수", x),
        _ => println!("{}\u{2190} 작은 수", value),
    }
    
    // 패턴 매칭 예제 (구조화된 데이터)
    let point = (3, 4);
    match point {
        (x, y) if x == y => println!("점: ({}, {}) - 대각선", x, y),
        (x, _) => println!("점: ({}, _) - X좌표만 표시", x),
        (_, y) => println!("점: (_, {}) - Y좌표만 표시", y),
    }
    
    // loop와 break/continue
    let mut sum = 0;
    for i in 1..=10 {
        if i % 2 == 0 {
            continue; // 짝수면 건너뛰기
        }
        sum += i;
    }
    println!("1~10 중 홀수의 합: {}", sum);
    
    // while loop
    let mut counter = 0;
    loop {
        if counter >= 5 {
            break;
        }
        println!("카운트: {}", counter);
        counter += 1;
    }
}
