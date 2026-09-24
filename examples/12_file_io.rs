// 12. 파일 입출력 (File I/O) - Rust에서의 파일 생성, 읽기, 덮어쓰기, 이어쓰기(Append) 및 줄 단위 읽기
//
// Rust의 표준 라이브러리 `std::fs` (File System) 및 `std::io` 모듈을 사용하여 
// 파일 시스템을 제어하는 다양한 방법을 다룹니다.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

fn main() -> io::Result<()> {
    println!("=== 🦀 Rust 파일 입출력 (File I/O) 종합 예제 ===\n");

    let file_path = "example_output.txt";

    // -------------------------------------------------------------
    // [1단계] 간단하게 텍스트 파일 쓰기 (fs::write)
    // -------------------------------------------------------------
    // `fs::write`는 파일 생성부터 내용 작성, 파일 닫기까지 한 번에 처리합니다.
    // 기존 파일이 이미 존재하면 내용을 덮어씁니다(Overwrite).
    println!("[1] fs::write 함수로 파일 새로 작성하기");
    let content = "안녕하세요! Rust 파일 입출력 예제입니다.\n첫 번째 줄입니다.\n두 번째 줄입니다.\n";
    fs::write(file_path, content)?;
    println!("  -> '{}' 파일이 성공적으로 생성되었습니다.\n", file_path);

    // -------------------------------------------------------------
    // [2단계] 간단하게 텍스트 파일 읽기 (fs::read_to_string)
    // -------------------------------------------------------------
    // `fs::read_to_string`은 파일 전체를 읽어 하나의 String 객체로 반환합니다.
    // 비교적 용량이 작은 텍스트 파일을 한 번에 읽을 때 유용합니다.
    println!("[2] fs::read_to_string 함수로 전체 파일 읽기");
    let read_content = fs::read_to_string(file_path)?;
    println!("--- 파일 내용 시작 ---");
    print!("{}", read_content);
    println!("--- 파일 내용 끝 ---\n");

    // -------------------------------------------------------------
    // [3단계] 파일 이어쓰기 (OpenOptions 사용)
    // -------------------------------------------------------------
    // 기존 파일에 내용 뒤에 덧붙이고(Append) 싶을 때는 `OpenOptions`를 사용합니다.
    // `.append(true)` 옵션을 주면 파일의 맨 끝에 새 내용이 추가됩니다.
    println!("[3] OpenOptions를 이용한 파일 이어쓰기 (Append)");
    let mut file = OpenOptions::new()
        .write(true)
        .append(true)   // 이어쓰기 모드 활성화
        .create(true)   // 파일이 없으면 새 파일 생성
        .open(file_path)?;

    // `writeln!` 매크로를 사용하여 파일에 한 줄을 추가합니다.
    writeln!(file, "세 번째 줄: OpenOptions를 이용해 덧붙인 내용입니다.")?;
    writeln!(file, "네 번째 줄: 파일 이어쓰기가 성공적으로 수행되었습니다.")?;
    println!("  -> 파일에 새로운 내용 2줄을 성공적으로 덧붙였습니다.\n");

    // -------------------------------------------------------------
    // [4단계] 대용량 파일을 위한 줄 단위 읽기 (BufReader)
    // -------------------------------------------------------------
    // `fs::read_to_string`은 파일 전체를 메모리에 한 번에 올립니다.
    // 파일 크기가 몇 백 MB 이상으로 클 경우, `BufReader`를 사용하여 한 줄씩 읽는 것이 메모리에 훨씬 안전합니다.
    println!("[4] BufReader를 이용한 줄 단위(Line-by-Line) 파일 읽기");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    // `lines()` 이터레이터(Iterator)를 통해 파일의 매 줄을 라인별로 처리합니다.
    for (line_number, line_result) in reader.lines().enumerate() {
        let line = line_result?;
        println!("  {:2}번째 줄 | {}", line_number + 1, line);
    }
    println!();

    // -------------------------------------------------------------
    // [5단계] 파일 정보(메타데이터) 및 존재 여부 확인
    // -------------------------------------------------------------
    println!("[5] 파일 메타데이터 및 존재 여부 확인 (std::path::Path)");
    let path = Path::new(file_path);

    if path.exists() {
        let metadata = fs::metadata(file_path)?;
        println!("  - 파일 존재 여부: 존재함 (true)");
        println!("  - 파일 크기: {} 바이트", metadata.len());
        println!("  - 읽기 전용 여부: {}", metadata.permissions().readonly());
        println!("  - 타입: {}", if metadata.is_file() { "일반 파일" } else { "디렉토리" });
    } else {
        println!("  - 파일이 존재하지 않습니다.");
    }
    println!();

    // -------------------------------------------------------------
    // [6단계] 생성했던 실습용 파일 정리 (삭제)
    // -------------------------------------------------------------
    println!("[6] 실습용 파일 정리 (fs::remove_file)");
    fs::remove_file(file_path)?;
    println!("  -> '{}' 실습 파일이 안전하게 삭제되었습니다.", file_path);

    println!("\n🎉 모든 파일 입출력 예제가 성공적으로 실행되었습니다!");
    Ok(())
}
