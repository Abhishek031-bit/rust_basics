use std::io::{self, Write};

struct StringOp {
    str: String,
}

impl StringOp {
    fn new(s: String) -> StringOp {
        StringOp { str: s }
    }

    fn encode(&self) {
        let mut new_str = String::with_capacity(self.str.len());
        for ch in self.str.chars() {
            let ascii = ch as u8;
            if ascii >= 65 && ascii <= 88 {
                new_str.push((ascii + 2) as char);
            } else if ascii == 89 {
                new_str.push('A');
            } else if ascii == 90 {
                new_str.push('B');
            } else if ascii >= 97 && ascii <= 120 {
                new_str.push((ascii + 2) as char);
            } else if ascii == 121 {
                new_str.push('a');
            } else if ascii == 122 {
                new_str.push('b');
            } else {
                new_str.push(ch);
            }
        }
        println!("{}", self.str);
        println!("{}", new_str);
    }
}

fn main() {
    print!("Enter a sentence: ");
    io::stdout().flush().unwrap();
    let mut sentence = String::new();
    io::stdin()
        .read_line(&mut sentence)
        .expect("Failed to read line");
    let string_op = StringOp::new(sentence.trim().to_string());
    string_op.encode();
}
