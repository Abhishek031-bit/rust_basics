use std::io::{self, Write};

fn encode(word: &str) -> i32 {
    let mut sum = 0;
    for ch in word.chars() {
        sum += ch as i32 - 64;
    }
    sum
}

fn main() {
    print!("Enter a sentence: ");
    io::stdout().flush().unwrap();
    let mut sentence = String::new();
    io::stdin()
        .read_line(&mut sentence)
        .expect("Failed to read line");
    sentence = sentence.trim().to_string();
    sentence = sentence.to_ascii_uppercase();
    if sentence.ends_with(['.', '?', '!', ',']) {
        sentence.remove(sentence.len() - 1);
        for word in sentence.trim().split(" ") {
            let sum = encode(word);
            println!("{word} = {sum}");
        }
        let mut words: Vec<&str> = sentence.split_ascii_whitespace().collect();
        words.sort_by(|a, b| encode(a).cmp(&encode(b)));
        let sorted_sentence = words.join(" ");
        println!("{}", sorted_sentence);
    } else {
        println!("Invalid sentence");
    }
}
