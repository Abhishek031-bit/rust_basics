use std::io::{self, Write};

fn main() {
    print!("Enter a number: ");
    io::stdout().flush().unwrap();
    let mut num = String::new();
    io::stdin()
        .read_line(&mut num)
        .expect("Failed to read line");
    let mut num: i32 = num.trim().parse().unwrap_or_default();
    let mut sum = 0;
    while num > 0 {
        sum += num % 10;
        num /= 10;
    }
    println!("Sum: {}", sum);
    if (sum & 1) == 0 {
        println!("Even");
    } else {
        println!("Odd");
    }
}
