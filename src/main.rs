use rand::RngExt;
use rand::random_range;

fn main() {
    let mut rng = rand::rng();
    let n: i8 = random_range(0.0_f32..=100.0).floor() as i8;
    println!("value: {}", n);
}
