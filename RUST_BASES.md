# Rust 기초 학습 노트 🦀

이 문서에서는 러스트(Rust) 언어의 핵심 개념을 단계별로 배운 내용을 정리했습니다.

---

## 1. 변수와 타입 (examples/01_variables.rs)

### 숫자 타입
- `let x = 42;` → i32로 자동 추론됨
- `let y: u8 = 255;` → 명시적 타입 지정

### 문자열
- 리터럴: `"러스트"` → `&str` 타입
- `format!()`을 사용해서 변수를 삽입할 수 있음

### bool (부울)
- `true`, `false` 두 값만 가능

### 문자열 인터폴레이션
```rust
println!("{} + {} = {}", x, y, x.wrapping_add(y));
```
- `{}` 안에 변수나 식을 넣으면 해당 위치에 표시됨
- Rust에서는 C/C++의 `%s`, `%d` 형식 지정자 대신 `{}`를 사용

---

## 2. 함수 (examples/02_functions.rs)

### 기본 함수 정의
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```
- 인자는 타입을 명시해야 함 (`a: i32`)
- 반환 타입도 명시 가능 (`-> i32`)

### 재귀 호출 (factorial)
```rust
fn factorial(n: u64) -> u64 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}
```
- 자신의 함수를 다시 호출하는 것

### 패턴 매칭과 guard
```rust
match value {
    x if x > 50 => ...,   // x가 50보다 크면
    _ => ...               // 그 외의 모든 경우
}
```

---

## 3. 조건문과 패턴 매칭 (examples/03_control_flow.rs)

### if 표현식
- `if`는 **표현식**으로, 값을 반환할 수 있음
- `if num > 50 { "큰 수" } else { "작은 수" }` → 문자열 리터럴을 반환

### match (패턴 매칭) - Rust의 핵심 기능!
```rust
match value {
    x if x > 50 => println!("{}\u{2190} 큰 수", x),
    x if x > 10 => println!("{}\u{2190} 중간 수", x),
    _ => println!("{}\u{2190} 작은 수", value),
}
```

### loop와 break/continue
- `for i in 1..=10` → 1부터 10까지 정수 범위 반복
- `continue`: 현재 반복을 건너뛰고 다음으로 이동
- `break`: 루프를 완전히 종료

---

## 4. 구조체(struct)와 열거형(enum) (examples/04_structs_and_enums.rs)

### 구조체 정의 및 사용
```rust
#[derive(Debug)]
struct Point { x: f64, y: f64 }

let p = Point::new(3.0, 4.0);
println!("점: {:?}", p); // {:?}은 디버그 형식 출력
```

### 구조체 메서드 구현
```rust
impl Point {
    fn new(x: f64, y: f64) -> Self { ... }
    fn distance_to_origin(&self) -> f64 { ... }
}
```
- `Self`는 현재 구조체를 의미

### 열거형(enum)
```rust
enum Color { Red(f64), Green(f64), Blue(f64) }
let color = Color::Red(255.0);
match color { Color::Red(v) => println!("빨간색: {}", v), ... }
```

---

## 5. 에러 처리 (examples/05_error_handling.rs)

### Result<T, E> 타입
- 성공/실패를 나타내는 enum
- `Ok(value)` 또는 `Err(error)` 두 가지 경우만 가능

#### `.ok()` - 실패 시 `None` 반환
```rust
let result: Option<i32> = Some(42).ok(); // None (실패할 수 있음)
let r2: Option<i32> = Ok(10).ok(); // 10 (성공)
```

#### Result 메서드 - `read_line()` 등에 붙는 것들
- `read_line()`은 `Result<String, Error>`를 반환하므로 다음 메서드를 사용 가능

| 메서드 | 설명 | 예시 |
|--------|------|------|
| `.expect("메시지")` | 실패 시 에러 메시지 출력 후 프로그램 종료 (panic) | `read_line().expect("입력 실패!")` → 성공: 문자열 반환, 실패: "입력 실패!" 출력 후 종료 |
| `.unwrap()` | 실패 시 빈 에러(`""`)만 출력 후 프로그램 종료 (panic) | `result.unwrap()` → 성공: 값 반환, 실패: "" 출력 후 종료 |
| `.unwrap_or(default)` | 실패 시 기본값 반환 (panic 없이!) | `Ok(5).unwrap_or(0)` → 5, `Err("에러").unwrap_or(0)` → 0 |
| `.map(func)` | 성공일 때만 함수 적용 (실패 시 원본 유지) | `Ok(10).map(|x| x * 2)` → 20, `Err(...).map(...)` → Err 유지 |
| `.and_then(func)` | 성공일 때 다음 Result로 변환 가능 | `Ok(5).and_then(|x| Ok(x + 3))` → Ok(8) |

```rust
use std::io::{self, Read};
let mut name = String::new();
// .expect() 사용: 실패 시 메시지 출력 후 종료
io::stdin().read_line(&mut name).expect("입력 실패!");
println!("안녕하세요, {}님!", name.trim());
```

---

### Option<T> 타입
- 값이 있을 수도 있고 없을 수도 있는 경우
- `Some(value)` 또는 `None`

---

## 6. 소유권과 차용 (examples/06_ownership.rs)

### 소유권 이동
```rust
let owned = String::from("Hello");
let borrowed = &owned;  // 참조만 가져옴, 소유권은 이동 안 됨
println!("borrowed: {}", borrowed);
// println!("{}", owned); → 소유권이 이미 이동했으므로 에러!
```

### 차용(Borrowing)
- `&T`: 불변 참조 (읽기 전용)
- `&mut T`: 변형 가능 참조 (수정 가능, 한 번만 가능)

### RefCell<T> - 동적 차용
```rust
let mut data = RefCell::new(0);
data.borrow_mut().set(5); // borrow_mut()을 통해 변경
println!("{}", *data.borrow());
```
- `Ref<'_, T>`: 불변 참조 (읽기)
- `RefMut<'_, T>`: 변형 가능 참조 (수정)

---

## 7. 제네릭 타입 (examples/07_generics.rs)

### 제네릭 함수
```rust
fn first<T>(vec: &Vec<T>) -> &T {
    // 임의의 타입에 대해 동작하는 함수
}
```

---

## 8. 타입 추론과 명시적 타입 사용 (examples/08_type_inference.rs)

### 숫자 타입 범위
- `i8`, `i16`, `i32`, `i64` 등 다양한 정수 타입 존재
- `_` 접두사를 사용하면 큰 수 표현 가능: `9_223_372_036_854_775_807`

### 문자열 타입 비교
| 타입 | 설명 | 예시 |
|------|------|------|
| `&str` | 문자열 리터럴 (임의) | `"Hello"` |
| `String` | 힙에 저장된 문자열 | `String::from("Rust")` |

### bool 타입과 참조 타입
- `true`, `false` 기본값 존재
- 소유권 이동: `let owned = ...; let borrowed = &owned;`

---

## 9. 표준 입출력 (examples/09_std_io.rs)

### 입력 읽기
```rust
use std::io::{self, Read};

let mut name = String::new();
io::stdin().read_line(&mut name).expect("입력 실패!");
println!("안녕하세요, {}님!", name.trim()); // trim()으로 줄바꿈 제거
```

### 출력하기
- `print!`: 줄바꿈 없이 출력 (한 줄로 붙어서 표시)
- `println!`: 줄바꿈 포함 출력 (각 줄에 표시됨)

---

## 10. print! vs println!, .trim() 기능 (examples/10_print_trim.rs)

### print! vs println! 차이점
| 함수 | 설명 | 예시 결과 |
|------|------|-----------|
| `println!("text")` | 줄바꿈 포함 출력 | `Hello\nWorld` → 각 줄에 표시됨 |
| `print!("text")` | 줄바꿈 없이 출력 | `HelloWorld` → 한 줄로 붙어서 표시됨 |

### .trim() 기능
- 문자열 양쪽의 **공백(스페이스, 탭, 줄바꿈 등)**을 제거하는 함수
- 입력 시 `read_line()`은 줄바꿈 문자(\n)를 포함해서 읽어옴
- `trim()` 적용하면 깔끔하게 처리됨

---

## 11. let vs let mut (examples/11_let_vs_mut.rs)

### 기본 개념
| 키워드 | 의미 | 설명 |
|--------|------|------|
| `let` | **불변** 변수 | 할당 후 값 변경 불가 (컴파일 에러) |
| `let mut` | **변수** | 할당 후 값을 재할당하거나 수정 가능 |

### 예시:
```rust
// let (불변) - 한 번만 할당 가능
let x = 42;
// x = 100;          // ❌ 에러! 불변 변수는 다시 할당 불가

println!("x = {}", x);   // 정상 출력

// let mut (변수) - 재할당 가능
let mut y = 25;
y = 30;                // ✅ 정상! 값 변경 가능
println!("y = {}", y);

y += 5;               // ✅ 수정도 가능
println!("y += 5 후, y = {}", y);   // 결과: 35
```

### 왜 이런 설계인가?

Rust는 **소유권 시스템**을 기반으로 하므로:
- `let`으로 정의하면 컴파일러가 **"이 값은 절대 바뀌지 않는다"**고 보장 → 메모리 최적화, 안전성 확보
- `let mut`로 정의하면 **"값을 바꿀 수 있다"**고 명시 → 컴파일러가 변형 가능한 것으로 추적

### 실전 팁:
```rust
// 함수에서 매개변수를 mutable으로 선언하지 않고 사용하려면?
fn add(a: i32, b: i32) -> i32 {  // ← a와 b는 불변 (값만 읽음)
    a + b                          // ← 다시 할당할 필요 없음
}

// 하지만 값을 변경해야 한다면?
let mut sum = 0;                  // ← 초기화 후 누적 가능
sum += value;                     // ✅ 정상
```

---

## 12. Cargo 사용법 (examples/00_cargo.toml)

### Cargo.toml 기본 구조
```toml
[package]
name = "my-rust-app"        # 프로젝트 이름
version = "0.1.0"            # 버전
edition = "2021"             # Rust 에디션 (2021 권장)

[dependencies]
serde = { version = "1", features = ["derive"] }  # 외부 의존성 추가
```

### 주요 명령어
| 명령어 | 설명 |
|--------|------|
| `cargo new <이름>` | 새 프로젝트 생성 |
| `cargo build` | 소스 코드 컴파일 (디버깅 모드) |
| `cargo build --release` | 최적화 컴파일 (배포용, 빠름) |
| `cargo run` | 빌드 후 실행 (`cargo build && cargo run`) |
| `cargo test` | 테스트 실행 |
| `cargo clippy` | 코드 품질 분석 및 개선 제안 |
| `cargo fmt` | 코드 포맷팅 자동 적용 |

### 의존성 관리
```toml
[dependencies]
# 기본 의존성 (dev도 가능)
serde = "1"

# dev-dependencies: 테스트/디버깅에서만 사용
[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }
```

### Workspace (다중 프로젝트)
```toml
# workspace/Cargo.toml
[workspace]
members = [
    "app1",
    "app2",
    ".cargo-workspace/lib"
]
```

---

## 13. Trait(트릿) - 인터페이스/추상화 (객체지향 유사 기능)

### 기본 개념
- Rust는 전통적인 클래스 기반 OOP를 지원하지 않음
- 대신 **Trait**으로 인터페이스/추상화 구현 가능

### Trait 정의 및 사용
```rust
trait Drawable {
    fn draw(&self);
}

struct Circle { radius: f64 }

impl Drawable for Circle {
    fn draw(&self) { println!("원의 반지름: {}", self.radius); }
}

// 여러 Trait 구현 가능 (다중 상속의 대안!)
trait Area { fn area(&self) -> f64; }
trait Shape { fn perimeter(&self) -> f64; }

impl Drawable for Circle { /* ... */ }
impl Area for Circle    { /* ... */ }
impl Shape for Circle   { /* ... */ }
```

### Trait Bound(제약조건)
- 제네릭에 Trait 조건 추가 가능 (OOP의 다형성 구현!)
```rust
fn print_shape<T: Drawable>(shape: &T) { shape.draw(); }
```

---

## 📚 학습 순서 요약

1. **변수와 타입** → 기본 데이터 타입 이해
2. **함수 정의** → 재귀 호출, 패턴 매칭
3. **조건문과 루프** → if 표현식, match, loop
4. **구조체와 열거형** → 사용자 정의 타입
5. **에러 처리** → Result, Option으로 안전한 코드 작성
6. **소유권과 차용** → Rust의 핵심 개념
7. **제네릭 타입** → 유연한 함수 구현
8. **타입 추론** → 자동 추론 vs 명시적 사용 비교
9. **표준 입출력** → 파일 읽기/쓰기, stdin/stdout
10. **print!와 trim!** → 출력 함수 차이와 공백 제거
11. **let vs let mut** → 불변 변수 vs 변수의 차이점
12. **Cargo 사용법** → 프로젝트 빌드, 의존성 관리
13. **Trait(트릿)** → 인터페이스/추상화, 다형성 구현

---

## 💡 Rust 학습의 핵심 포인트

- **소유권 시스템**: 메모리 관리가 자동화되어 안전성 보장
- **패턴 매칭**: 강력한 데이터 처리 능력 제공
- **에러 처리**: 런타임 에러 최소화 (panic 대신 Result/Option 사용)
- **타입 추론**: 타입을 명시하지 않아도 자동으로 결정됨
- **표준 입출력**: 파일 I/O, stdin/stdout 기본 기능
- **Trait 시스템**: OOP의 인터페이스/다형성 구현 가능
