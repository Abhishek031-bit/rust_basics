use std::io::{self, Write};

struct CaseConvert {
    str: String,
    converted: String,
}
impl CaseConvert {
    fn get_str(&mut self) {
        print!("Enter a string: ");
        io::stdout().flush().unwrap();
        let mut str = String::new();
        io::stdin()
            .read_line(&mut str)
            .expect("Failed to read line");
        self.str = str.trim().to_string();
    }

    fn convert(&mut self) {
        for ch in self.str.chars() {
            if ch.is_ascii_uppercase() {
                self.converted.push(ch.to_ascii_lowercase());
            } else {
                self.converted.push(ch.to_ascii_uppercase());
            }
        }
    }

    fn display(&self) {
        println!("Original String:  {}", self.str);
        println!("Converted String: {}", self.converted);
    }
}

fn main() {
    let mut s = CaseConvert {
        str: String::new(),
        converted: String::new(),
    };
    s.get_str();
    s.convert();
    s.display();
}
