use std::io::{self, Write};

fn main() {
    print!("Enter a string: ");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    let (mut lower, mut upper) = (String::new(), String::new());
    for ch in s.trim().chars() {
        if ch.is_ascii_lowercase() {
            lower.push(ch);
        } else if ch.is_ascii_uppercase() {
            upper.push(ch);
        }
    }
    println!("Output: {}", lower + upper.as_str());
}
