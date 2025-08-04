use std::{
    cmp::{max, min},
    i32::{MAX, MIN},
    io::{self, Write},
};

fn main() {
    let (mut largest_even, mut smallest_odd) = (MIN, MAX);
    loop {
        print!("Enter a number (0 to stop): ");
        io::stdout().flush().unwrap();
        let mut num = String::new();
        io::stdin()
            .read_line(&mut num)
            .expect("Failed to read line");
        let num: i32 = num.trim().parse().unwrap_or_default();
        if num == 0 {
            break;
        }
        if (num & 1) == 0 {
            largest_even = max(largest_even, num);
        } else {
            smallest_odd = min(smallest_odd, num);
        }
    }
    println!("Largest Even: {}", largest_even);
    println!("Smallest Odd: {}", smallest_odd);
}
