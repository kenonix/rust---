// 11. let vs let mut 차이점 설명

fn main() {
    // === let (불변 변수) ===
    
    let x = 42;           // 값을 할당
    // x = 100;            // 에러! 불변 변수는 다시 할당 불가
    
    println!("=== let 예제 (불변) ===");
    println!("x = {}", x);
    
    // === let mut (변수) ===
    
    let mut y = 25;       // 값을 할당
    y = 30;               // 재할당 가능!
    println!("y = {}", y);
    
    y += 5;               // 수정 가능
    println!("y += 5 후, y = {}", y);
    
    // === 차이점 요약 ===
    println!("\n=== let vs let mut 차이점 ===");
    println!("let: 값이 변경될 수 없음 (불변)");
    println!("let mut: 값을 변경할 수 있음 (변수)");
}
