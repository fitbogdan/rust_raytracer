use rand::rng;

fn main() {
    let x: i32 = rand::thread_rng().gen_range(0.0..1.0);
    println!("{}", x);

}