use std::io::{self, Write};

const ARR: [&str; 10] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];

struct Convert {
    n: i32,
}

impl Convert {
    fn new() -> Self {
        Convert { n: 0 }
    }
    fn inp_num(&mut self) {
        print!("Enter a number: ");
        io::stdout().flush().unwrap();
        let mut num = String::new();
        io::stdin()
            .read_line(&mut num)
            .expect("Failed to read line");
        self.n = num.trim().parse().expect("Must be a valid number")
    }
    fn ext_digit(&mut self) {
        if self.n <= 9 {
            print!("{} ", Convert::num_to_words(self.n));
            return;
        }
        let s = self.n.to_string();
        let first = s.chars().next().unwrap();
        let first_digit: i32 = first.to_digit(10).unwrap() as i32;
        let rest_str: String = s.chars().skip(1).collect(); // everything from index 1 onward
        self.n = rest_str.parse().unwrap_or(0);
        print!("{} ", Convert::num_to_words(first_digit));
        self.ext_digit();
    }
    fn num_to_words(n: i32) -> String {
        ARR[n as usize].to_string()
    }
}

fn main() {
    let mut conv = Convert::new();
    conv.inp_num();
    conv.ext_digit();
}
