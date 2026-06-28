// 10. print! vs println!, .trim() 기능 설명

fn main() {
    // === print! vs println! 차이점 ===
    
    let greeting = "안녕하세요";
    let name = "홍명보";
    
    // println!: 줄바꿈 포함 출력 (각 줄에 표시)
    println!("=== println! 예제 ===");
    println!("{}", greeting);  // 안녕하세요
    println!("{}", name);       // 홍명보
    
    // print!: 줄바꿈 없이 출력 (한 줄로 붙어서 표시)
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).expect("입력 실패!");
    
    println!("\n=== print! 예제 ===");
    print!("{}", line.trim());  // 입력값을 공백 제거 후 한 줄로 출력
    
    // === .trim() 기능 설명 ===
    
    let s1 = "  Hello World  ";
    let s2 = "\tHello\t";
    let s3 = "Hello\nWorld";
    
    println!("\n=== .trim() 예제 ===");
    println!("s1: '{}' → trim 후 '{}'", s1, s1.trim());
    println!("s2: '{}' → trim 후 '{}'", s2, s2.trim());
    println!("s3: '{}' → trim 후 '{}'", s3, s3.trim());
    
    // .trim()은 양쪽 공백(스페이스, 탭, 줄바꿈 등) 제거
}
