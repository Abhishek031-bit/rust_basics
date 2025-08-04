use std::{
    collections::HashMap,
    io::{self, Write},
};

fn main() {
    print!("Enter first string: ");
    io::stdout().flush().unwrap();
    let mut string1 = String::new();
    io::stdin()
        .read_line(&mut string1)
        .expect("Failed to read line");
    print!("Enter second string: ");
    io::stdout().flush().unwrap();
    let mut string2 = String::new();
    io::stdin()
        .read_line(&mut string2)
        .expect("Failed to read line");
    let (string1, string2) = (string1.trim(), string2.trim());
    let mut map: HashMap<String, u8> = HashMap::new();
    frequency(string1, &mut map);
    frequency(string2, &mut map);
    for (key, value) in &map {
        if value >= &(1 as u8) {
            println!("{}", key);
        }
    }
}

fn frequency(s: &str, map: &mut HashMap<String, u8>) {
    for word in s.split_ascii_whitespace() {
        if map.contains_key(word) {
            map.insert(word.to_string(), map.get(word).unwrap() + 1);
        } else {
            map.insert(word.to_string(), 0);
        }
    }
}
