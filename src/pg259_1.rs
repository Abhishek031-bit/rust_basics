use std::io::{self, Write};

fn main() {
    print!("Enter a string: ");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    let (
        mut lowest_ascii_lower,
        mut highest_ascii_lower,
        mut lowest_ascii_upper,
        mut highest_ascii_upper,
    ) = ('z' as u8, 'a' as u8, 'Z' as u8, 'A' as u8);
    for ch in s.trim().chars() {
        let c = ch as u8;
        if !((c >= 65 && c <= 90) || (c >= 97 && c <= 122)) {
            continue;
        }
        if c <= 90 {
            if c < lowest_ascii_upper {
                lowest_ascii_upper = c;
            }
            if c > highest_ascii_upper {
                highest_ascii_upper = c;
            }
        } else if c >= 97 {
            if c < lowest_ascii_lower {
                lowest_ascii_lower = c;
            }
            if c > highest_ascii_lower {
                highest_ascii_lower = c;
            }
        }
    }
    println!(
        "The character with lowest ASCII code in lower case: {}",
        lowest_ascii_lower as char
    );
    println!(
        "The character with highest ASCII code in lower case: {}",
        highest_ascii_lower as char
    );
    println!(
        "The character with lowest ASCII code in upper case: {}",
        lowest_ascii_upper as char
    );
    println!(
        "The character with highest ASCII code in upper case: {}",
        highest_ascii_upper as char
    );
}
