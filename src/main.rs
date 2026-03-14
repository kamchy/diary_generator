use rand::prelude::*;
use rand::rngs::StdRng;
use std::env::args;

fn main() {
    let mut rng = StdRng::seed_from_u64(2); //rand::rng();
    let args: Vec<String> = args().collect();
    let c = &args[1];
    let count = c.parse::<i32>().expect("Should provide int value");
    generate(&mut rng, count);
}
fn random_line<T: Rng>(rnd: &mut T) -> String {
    let y = rnd.random_range(1978..2025);
    let m = rnd.random_range(1..12);
    let d = rnd.random_range(1..28);
    let randnum = rnd.random_range(1..10000);
    format!("{y}-{m:02}-{d:02} Anniversary data_{randnum}")
}
fn generate<T: Rng>(rng: &mut T, cnt: i32) {
    (0..cnt).for_each(|_| println!("{}", random_line(rng)));
}
