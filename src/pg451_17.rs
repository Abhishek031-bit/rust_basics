use std::{
    collections::HashSet,
    io::{self, Write},
};

struct TheString {
    str: String,
    len: usize,
    word_count: u8,
    cons: u8,
}

impl TheString {
    // fn new()->TheString{
    //     TheString { str: String::new(), len: 0, word_count: 0, cons: 0 }
    // }

    fn new(ds: String) -> TheString {
        let len = ds.len();
        TheString {
            str: ds,
            len: len,
            word_count: 0,
            cons: 0,
        }
    }

    fn count_freq(&mut self) {
        let vowels = HashSet::from(['a', 'e', 'i', 'o', 'u']);
        for ch in self.str.chars() {
            if ch == ' ' {
                self.word_count += 1;
            }
            if ch == ' ' {
                continue;
            }
            let c = ch.to_ascii_lowercase();
            if !vowels.contains(&c) {
                self.cons += 1;
            }
        }
        self.word_count += 1;
    }
    fn display(&self) {
        println!("Original String:   {}", self.str);
        println!("Length:            {}", self.len);
        println!("No. of words:      {}", self.word_count);
        println!("No. of consonants: {}", self.cons);
    }
}

fn main() {
    print!("Enter a sentence: ");
    io::stdout().flush().unwrap();
    let mut sentence = String::new();
    io::stdin()
        .read_line(&mut sentence)
        .expect("Failed to read line");
    let mut the_string = TheString::new(sentence.trim().to_string());
    the_string.count_freq();
    the_string.display();
}
