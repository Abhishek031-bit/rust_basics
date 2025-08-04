use std::io::{self, Write};

fn main() {
    print!("Enter a number: ");
    io::stdout().flush().unwrap();
    let mut num = String::new();
    io::stdin()
        .read_line(&mut num)
        .expect("Failed to read line");
    let num: i32 = num.trim().parse().unwrap_or_default();
    let mut number_of_digits = 0;
    let mut num1 = num;
    while num1 != 0 {
        number_of_digits += 1;
        num1 /= 10;
    }
    println!("Number of digits in {}: {}", num, number_of_digits);
    let new_num = number_of_digits * 10 + num % 10;
    println!("New number: {}", new_num);
}
