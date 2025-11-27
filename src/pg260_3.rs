use std::io::{self, Write};

fn main() {
    print!("Enter a string: ");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    s = s.trim().to_ascii_lowercase();
    let mut ch: Vec<char> = s.chars().collect();
    ch.sort();
    println!("Alphabetical order: {}", ch.iter().collect::<String>());
    let start = ch[0] as u8;
    let end = *ch.last().unwrap() as u8;
    for c in start..=end {
        print!("{}", c as char);
    }
}
