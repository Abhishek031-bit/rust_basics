fn main() {
    for i in 5..=500 {
        let square_root = (i as f32).sqrt() as i32;
        if square_root * square_root == i {
            print!("{} ", i);
        }
    }
}
