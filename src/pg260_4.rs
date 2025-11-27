use std::{
    collections::HashMap,
    io::{self, Write},
};

fn main() {
    print!("Enter a string: ");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    s = s.trim().to_string();
    let mut map: HashMap<char, u8> = HashMap::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_ascii_whitespace() {
            continue;
        }
        if map.contains_key(&ch) {
            map.insert(ch, *map.get(&ch).unwrap() + 1);
        } else {
            map.insert(ch, 1);
        }
    }
    for (k, v) in map {
        println!("{}: {}", k, v);
    }
}
