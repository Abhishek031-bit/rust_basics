use std::io::{self, Write};

fn main() {
    print!("Enter a sentence: ");
    io::stdout().flush().unwrap();
    let mut sentence = String::new();
    io::stdin()
        .read_line(&mut sentence)
        .expect("Failed to read line");
    for word in sentence.trim().split_ascii_whitespace() {
        consecutive_letters(word);
    }
}

fn consecutive_letters(word: &str) {
    let new_word = word.to_ascii_uppercase();
    for i in 0..new_word.len() - 1 {
        if new_word.as_bytes()[i] + 1 == new_word.as_bytes()[i + 1] {
            println!("{}", new_word);
        }
    }
}
