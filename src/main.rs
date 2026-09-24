use std::io;
use rand::prelude::*;
use rand::rngs::StdRng;
use rand::SeedableRng;

pub struct dragon{
    hart: i64,
}

impl dragon{
    pub fn new(hart: i64) -> Self{
        dragon{hart}
    }
    pub fn attack(&mut self, damage: i64){
        self.hart -= damage;
    }
    pub fn is_alive(&self) -> bool{
        self.hart > 0
    }
}

fn main() {
    //드래곤 생성
    let mut rng = StdRng::seed_from_u64(42); // 시드값을 고정하여 동일한 난수 생성
    let start: u64 = 100_000_000;
    let end: u64 = 900_000_000_000_000;
    let hart: i64 = rng.gen_range(start..=end) as i64; // 1부터 15까지의 난수 생성
    let mut a = dragon::new(hart);
    
    //안내
    println!("드래곤의 체력: {}", a.hart);
    println!("드래곤을 공격하세요! (1~15 사이의 숫자를 입력하세요)");
    let mut input = String::new();
    let mut total_damage = 0;
    while a.is_alive() {
        input.clear();
        io::stdin().read_line(&mut input).expect("입력 실패!");
        let damage: i64 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("유효한 숫자를 입력하세요!");
                continue;
            }
        };
        total_damage += damage;
        a.attack(damage);
        println!("드래곤에게 {}의 데미지를 입혔습니다.", damage);
        println!("드래곤의 체력: {}", a.hart);
    }
    println!("드래곤을 물리쳤습니다! 총 데미지: {}", total_damage);
    //키 값 생성
    let mut rng = StdRng::seed_from_u64(42); // 시드값을 고정하여 동일한 난수 생성
    let mut a:[i32;20] = [0;20];
    for i in 0..20 {
        a[i] = rng.gen_range(1..=15); // 1부터 15까지의 난수 생성
    }
    //키 값 출력
    println!("키 값: {:?}", a);
}