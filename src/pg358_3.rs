use std::io::{self, Write};

fn main() {
    print!("Enter a sentence: ");
    io::stdout().flush().unwrap();
    let mut sentence = String::new();
    io::stdin()
        .read_line(&mut sentence)
        .expect("Failed to read line");
    let mut count = 0;
    for word in sentence.split_ascii_whitespace() {
        if word.len() >= 3 && is_palindrome(word) {
            count += 1;
        }
    }
    println!("Frequency of palindrome word = {}", count);
}

fn is_palindrome(s: &str) -> bool {
    s == s.chars().rev().collect::<String>()
}
