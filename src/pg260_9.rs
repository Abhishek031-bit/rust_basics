use std::{
    collections::HashMap,
    io::{self, Write},
};

fn main() {
    print!("Enter length: ");
    io::stdout().flush().unwrap();
    let mut len = String::new();
    io::stdin()
        .read_line(&mut len)
        .expect("Failed to read line");
    let len: usize = len.trim().parse().expect("Please type a number!");
    if len > 6 {
        println!("Error! Length of String should not exceed 6 characters!");
        return;
    }
    print!("Enter the string: ");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    s = s.trim().to_string();
    if s.len() != len {
        println!(
            "Error! Length of String should not exceed {} characters!",
            len
        );
    }
    let string_array: Vec<char> = s.chars().collect();
    let char_possible = vec!['A', 'C', 'E', 'G', 'I', 'K'];
    for i in 0..(len - 1) {
        let c0 = string_array[i];
        let c1 = string_array[i + 1];
        if (c0 as u8).abs_diff(c1 as u8) == 1 {
            println!("Invalid! Only alternate letters permitted!");
            return;
        }
        if !c0.is_ascii_uppercase() || !c1.is_ascii_uppercase() {
            println!("Invalid! Only uppercase letters permitted!");
            return;
        }
        if !char_possible.contains(&c0) || !char_possible.contains(&c1) {
            println!("Invalid! Only allowed characters are A, C, E, G, I, K!");
            return;
        }
    }
    let mut map: HashMap<char, u8> = HashMap::with_capacity(char_possible.len());
    for ch in string_array {
        *map.entry(ch).or_insert(0) += 1;
    }
    for (_, v) in map {
        if v == 2 {
            println!("Invalid! No repetition of characters allowed!");
            return;
        }
    }
    println!("Valid");
}
