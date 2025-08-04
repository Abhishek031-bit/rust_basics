fn main() {
    let total = 20;
    let (mut a, mut b) = (0, 1);
    let mut c;
    print!("{} {} ", a, b);
    for _ in 2..total {
        c = a + b;
        print!("{} ", c);
        a = b;
        b = c;
    }
}
