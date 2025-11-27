use std::io::{self, Write};

fn main() {
    print!("Enter a sentence: ");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    for word in s.split_ascii_whitespace() {
        let reversed: String = word.chars().rev().collect();
        print!("{} ", reversed)
    }
}
