use std::io::{self, Write};

struct StringManip {
    s: String,
}
impl StringManip {
    fn get_str(&mut self) {
        print!("Enter a sentence: ");
        io::stdout().flush().unwrap();
        let mut sentence = String::new();
        io::stdin()
            .read_line(&mut sentence)
            .expect("Failed to read line");
        self.s = sentence.trim().to_string();
    }

    fn reverse(&self) {
        for word in self.s.split_ascii_whitespace() {
            print!("{} ", word.chars().rev().collect::<String>());
        }
    }
}

fn main() {
    let mut s = StringManip { s: String::new() };
    s.get_str();
    s.reverse();
}
