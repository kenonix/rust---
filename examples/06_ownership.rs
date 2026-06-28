// 6. 소유권과 차용(Ownership & Borrowing) - Rust의 가장 독특한 핵심 개념!

use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    println!("=== 소유권 예제 ===");
    
    // 기본 소유권 이동(move semantics)
    let s1 = String::from("Hello");
    let s2 = s1; // s1은 더 이상 사용 불가 (이동됨!)
    println!("s2: {}", s2);
    // println!("{}", s1); // 컴파일 에러! 소유권이 이동했기 때문에
    
    // 복사(Copy 타입) - 숫자는 자동으로 복사 가능
    let n = 42;
    let _m = n; // 복사됨, n은 여전히 유효
    println!("n={}", n);
    
    println!("\n=== 차용(Borrowing) 예제 ===");
    
    // 참조(Reference) - 값의 주소만 빌림
    let s3 = String::from("안녕하세요");
    let r1: &String = &s3;  // & (불변 참조)
    println!("r1: {}", r1);
    // r1.push('!'); // 컴파일 에러! 불변 참조는 수정 불가
    
    // mutable 참조
    let mut s4 = String::from("변수");
    let r2: &mut String = &mut s4;  // &mut (가변 참조)
    println!("r2: {}", r2);
    r2.push('!'); // 수정 가능
    println!("s4: {}", s4); // "변수!"
    
    println!("\n=== 스택 vs 힙 메모리 ===");
    
    let _stack_val = 10;          // 스택에 저장됨 (숫자는 Copy)
    let heap_val = String::from("힙"); // 힙에 저장됨
    
    // 소유권 이동 시 복사 없이 이동!
    let s5 = String::from("이동 전");
    let s6 = s5;  // 이동 (move), s5는 더 이상 사용 불가
    println!("s6: {}", s6);
    
    println!("\n=== 참조 카운팅(Rc) 예제 ===");
    
    // Rc<T> - 참조 카운팅, 여러 곳에서 같은 값을 공유할 때
    let shared = Rc::new(String::from("공유 데이터"));
    let _shared1 = Rc::clone(&shared);
    let _shared2 = Rc::clone(&shared);
    
    println!("Rc count: {}", Rc::strong_count(&shared)); // 3
    
    println!("\n=== Borrow Cell 예제 ===");
    
    // RefCell<T> - 소유권 없이도 변경 가능한 값을 저장 (런타임 검증!)
    let mut cell = RefCell::new(String::from("초기값"));
    println!("RefCell: {}", cell.borrow());
    *cell.borrow_mut() = "변경됨".to_string();
    println!("RefCell: {}", cell.borrow());
}
