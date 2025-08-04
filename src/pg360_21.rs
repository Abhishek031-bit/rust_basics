use std::io::{self, Write};

fn main() {
    print!("Enter a word: ");
    io::stdout().flush().unwrap();
    let mut word = String::new();
    io::stdin()
        .read_line(&mut word)
        .expect("Failed to read line");
    let word = word.trim();
    if is_happy(word) {
        println!("{} is a happy word", word);
    } else {
        println!("{} is not a happy word", word);
    }
}

fn is_happy(word: &str) -> bool {
    let mut sum = 0;
    for mut ch in word.chars() {
        ch = ch.to_ascii_uppercase();
        sum += sum_of_digits(ch as u32 - 64);
    }
    if sum == 1 {
        return true;
    }
    let mut n = sum;
    while n > 9 {
        sum = sum_of_digits(n);
        n = sum;
        if sum == 1 {
            return true;
        }
    }
    false
}

fn sum_of_digits(n: u32) -> u32 {
    n.to_string()
        .chars()
        .map(|c| {
            let d = c.to_digit(10).unwrap();
            d * d
        })
        .sum()
}
