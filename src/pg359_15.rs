use std::{
    collections::HashMap,
    io::{self, Write},
    process::exit,
};

fn main() {
    print!("Sample Input: ");
    io::stdout().flush().unwrap();
    let mut sentence = String::new();
    io::stdin()
        .read_line(&mut sentence)
        .expect("Failed to read line");
    if sentence.chars().last().unwrap() != '.' {
        println!("Sentence must end with '.'");
        exit(0);
    }
    let mut map: HashMap<String, usize> = HashMap::new();
    for word in sentence.split_ascii_whitespace() {
        let new_word = format!(
            "{}{}{}",
            &word[..1].to_ascii_uppercase(),
            &word[1..word.len() - 1],
            &word[word.len() - 1..].to_ascii_lowercase()
        );
        let len = new_word.len();
        map.insert(new_word, len);
    }
    let mut _vec: Vec<()>;
}
