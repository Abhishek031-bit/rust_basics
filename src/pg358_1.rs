use std::io::{self, Write};

fn main() {
    let (mut longest_word, mut len) = (String::new(), 0);
    for i in 0..4 {
        print!("Enter {}th word: ", i + 1);
        io::stdout().flush().unwrap();
        let mut word = String::new();
        io::stdin()
            .read_line(&mut word)
            .expect("Failed to read line");
        if word.trim().len() > len {
            len = word.len();
            longest_word = word.trim().to_string();
        }
    }
    println!("Longest Word: {}", longest_word);
    println!("Length: {}", len);
}
