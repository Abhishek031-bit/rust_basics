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
    let mut sentence = sentence.trim().to_string();
    if sentence.ends_with('.') || sentence.ends_with('?') {
        sentence.pop();
        println!("Word\tVowels\tConsonants");
        for word in sentence.split_whitespace() {
            operate(word);
        }
    } else {
        panic!("Sentence must end with . or ?");
    }
}

fn operate(word: &str) {
    let new_word = format!("{}{}", &word[..1].to_uppercase(), &word[1..]);
    let (mut vowels, mut consonants) = (0, 0);
    let vowels_set: HashSet<char> = vec!['a', 'e', 'i', 'o', 'u'].into_iter().collect();
    for ch in new_word.chars() {
        let ch = ch.to_ascii_lowercase();
        if vowels_set.contains(&ch) {
            vowels += 1;
        } else {
            consonants += 1;
        }
    }
    println!("{}\t {}\t {}", new_word, vowels, consonants);
}
