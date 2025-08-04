use std::io::{self, Write};

struct Vowel {
    s: String,
    c: u32,
}
impl Vowel {
    fn new() -> Vowel {
        Vowel {
            s: String::new(),
            c: 0,
        }
    }

    fn get_str(&mut self) {
        print!("Enter a string: ");
        io::stdout().flush().unwrap();
        let mut str = String::new();
        io::stdin()
            .read_line(&mut str)
            .expect("Failed to read line");
        self.s = str.trim().to_string();
    }
    fn get_vowel(&mut self) {
        for ch in self.s.chars() {
            let ch = ch.to_ascii_lowercase();
            if ch == 'a' || ch == 'e' || ch == 'i' || ch == 'o' || ch == 'u' {
                self.c += 1;
            }
        }
    }

    fn display(&self) {
        println!("Original String: {}", self.s);
        println!("No. of vowels:   {}", self.c);
    }
}

fn main() {
    let mut s = Vowel::new();
    s.get_str();
    s.get_vowel();
    s.display();
}
