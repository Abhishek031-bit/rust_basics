use std::io::{self, Write};

fn main() {
    print!("Enter a word: ");
    io::stdout().flush().unwrap();
    let mut word = String::new();
    io::stdin()
        .read_line(&mut word)
        .expect("Failed to read line");
    let word = word.trim().to_ascii_lowercase();
    let (mut a, mut e, mut i, mut o, mut u) = (0, 0, 0, 0, 0);
    for c in word.chars() {
        match c {
            'a' => a += 1,
            'e' => e += 1,
            'i' => i += 1,
            'o' => o += 1,
            'u' => u += 1,
            _ => (),
        }
    }
    println!("a: {}, e: {}, i: {}, o: {}, u: {}", a, e, i, o, u);
}
