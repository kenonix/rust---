// 9. 표준 입출력 (std::io) - 입력, 출력, 파일 읽기/쓰기

use std::io::{self, Read, Write};

fn main() {
    // === stdin에서 읽기 ===
    println!("이름을 입력하세요:");
    
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("입력 실패!");
    
    println!("안녕하세요, {}님!", name.trim());
    
    // === stdout에 출력하기 ===
    println!("숫자를 입력하세요: ");
    let mut num_str = String::new();
    io::stdin().read_line(&mut num_str).expect("입력 실패!");
    
    let number: i32 = num_str.trim().parse()
        .expect("유효한 숫자만 입력해주세요!");
    
    println!("\n{}의 제곱은 {}입니다!", number, number * number);
}
