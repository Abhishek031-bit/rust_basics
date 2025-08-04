use std::{
    collections::HashSet,
    io::{self, Write},
};

fn main() {
    print!("Enter a sentence: ");
    io::stdout().flush().unwrap();
    let mut sentence = String::new();
    io::stdin()
        .read_line(&mut sentence)
        .expect("Failed to read line");
    for word in sentence.split_whitespace() {
        print!("{} ", to_piglatin(word));
    }
}

fn to_piglatin(word: &str) -> String {
    let mut result = String::new();
    let vowels: HashSet<char> = vec!['A', 'E', 'I', 'O', 'U'].into_iter().collect();
    for (idx, ch) in word.char_indices() {
        if vowels.contains(&ch) {
            result.push_str(&word[idx..]);
            result.push_str(&word[..idx]);
            result.push_str("AY");
            break;
        }
    }
    result
}
