use std::io::{self, Write};

fn main() {
    print!("Enter a number: ");
    io::stdout().flush().unwrap();
    let mut num = String::new();
    io::stdin()
        .read_line(&mut num)
        .expect("Failed to read line");
    let num: i32 = num.trim().parse().unwrap_or_default();
    if is_smith(num) {
        println!("{} is a smith number", num);
    } else {
        println!("{} is a smith number", num);
    }
}

fn is_smith(mut n: i32) -> bool {
    let sum_digits = sum_of_digits(n);
    let mut prime_sum = 0;
    while (n & 1) == 0 {
        prime_sum += 2;
        n >>= 1;
    }
    let sqrt = (n as f32).sqrt() as i32;
    for i in (3..=sqrt).step_by(2) {
        while n % i == 0 {
            prime_sum += sum_of_digits(i);
            n /= i;
        }
    }
    if n > 1 {
        prime_sum += sum_of_digits(n);
    }
    sum_digits == prime_sum
}

fn sum_of_digits(mut n: i32) -> i32 {
    if n < 10 {
        return n;
    }
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}
