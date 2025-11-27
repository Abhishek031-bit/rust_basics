use std::io::{self, Write};

fn main() {
    print!("Input:  ");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    s = s.trim().to_string();
    if s.len() < 3 || s.len() > 100 {
        println!("Invalid length");
        return;
    }
    print!("Output: ");
    for ch in s.chars() {
        if ch.is_ascii_alphabetic() {
            if (ch >= 'A' && ch <= 'M') || (ch >= 'a' && ch <= 'm') {
                print!("{}", (ch as u8 + 13) as char);
            } else {
                print!("{}", (ch as u8 - 13) as char);
            }
        } else {
            print!("{}", ch);
        }
    }
}
