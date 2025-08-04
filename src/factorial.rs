use std::io::{self, Write};

fn main() {
    loop {
        print!("Enter a number: ");
        io::stdout().flush().unwrap();
        let mut num = String::new();
        io::stdin()
            .read_line(&mut num)
            .expect("Failed to read line");
        let num: i32 = num.trim().parse().unwrap_or_default();
        if num <= 0 {
            continue;
        }
        let mut factorial = 1;
        for i in 2..=num {
            factorial *= i;
        }
        println!("{}! = {}", num, factorial);
        break;
    }
}
