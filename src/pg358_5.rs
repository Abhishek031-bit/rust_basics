use std::io::{self, Write};

fn main() {
    print!("Enter a name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let words: Vec<&str> = name.split_ascii_whitespace().collect();
    let result = format!("{}, {} {}", &words[2], &words[0], &words[1]);
    println!("{}", result);
}
