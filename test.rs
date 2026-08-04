fn main() {
    let mut my_vec = vec![1, 2, 3];
    my_vec.push(4);

    for obj in &my_vec{
        println!("{}", obj);
    }

}