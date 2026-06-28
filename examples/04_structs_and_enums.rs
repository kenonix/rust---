// 4. 구조체(struct)와 열거형(enum)
// Rust의 강력한 데이터 타입 시스템

#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
    
    fn distance_to_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

#[derive(Debug)]
enum Color {
    Red(f64),
    Green(f64),
    Blue(f64),
}

#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
    color: Color,
}

fn main() {
    // 구조체 사용
    let p = Point::new(3.0, 4.0);
    println!("점: {:?}", p);
    println!("원점까지 거리: {}", p.distance_to_origin());
    
    // 열거형 사용
    let color = Color::Red(255.0);
    match color {
        Color::Red(v) => println!("빨간색: {}", v),
        Color::Green(v) => println!("초록색: {}", v),
        Color::Blue(v) => println!("파란색: {}", v),
    }
    
    // 구조체 + 열거형 조합
    let rect = Rectangle {
        width: 10.0,
        height: 5.0,
        color: Color::Green(128.0),
    };
    println!("사각형: {:?}", rect);
    println!("넓이: {}", rect.width * rect.height);
}
