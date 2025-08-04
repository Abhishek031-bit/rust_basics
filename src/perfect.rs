use std::io::{self, Write};
fn main() {
    print!("Enter a number: ");
    io::stdout().flush().unwrap();
    let mut num = String::new();
    io::stdin()
        .read_line(&mut num)
        .expect("Failed to read line");
    let num: i32 = num.trim().parse().unwrap_or_default();
    if num <= 0 {
        panic!("Please enter a positive number");
    }
    let mut sum = 1;
    for i in 2..=num / 2 {
        if num % i == 0 {
            sum += i;
        }
    }
    if sum == num {
        println!("{} is a perfect number", num);
    } else {
        println!("{} is not a perfect number", num);
    }
}
