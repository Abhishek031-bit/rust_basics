use std::io::{self, Write};

fn main() {
    print!("Enter string 1: ");
    io::stdout().flush().unwrap();
    let mut str1 = String::new();
    io::stdin()
        .read_line(&mut str1)
        .expect("Failed to read line");
    print!("Enter string 2: ");
    io::stdout().flush().unwrap();
    let mut str2 = String::new();
    io::stdin()
        .read_line(&mut str2)
        .expect("Failed to read line");
    let mut str3 = String::new();
    let chars1: Vec<char> = str1.trim().chars().collect();
    let chars2: Vec<char> = str2.trim().chars().collect();
    let len = chars2.len();
    for i in 0..chars1.len() {
        str3.push(chars1[i]);
        str3.push(chars2[len - 1 - i]);
    }
    println!("{}", str3);
}
