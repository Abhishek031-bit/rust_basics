use std::io::{self, Write};

fn main() {
    print!("Enter a name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let name = name.trim();
    println!("{}", short_form(name));
}

fn short_form(name: &str) -> String {
    let words: Vec<&str> = name.split_ascii_whitespace().collect();
    format!("{}.{}. {}", &words[0][..1], &words[1][..1], words[2])
}
