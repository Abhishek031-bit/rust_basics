use std::io::{self, Write};

fn main() {
    let (mut positive_even, mut positive_odd, mut negative_even, mut negative_odd) = (0, 0, 0, 0);
    loop {
        print!("Enter a number (0 to stop): ");
        io::stdout().flush().unwrap();
        let mut num = String::new();
        io::stdin()
            .read_line(&mut num)
            .expect("Failed to read line");
        let mut num: i32 = num.trim().parse().unwrap_or_default();
        if num == 0 {
            break;
        }
        if num > 0 {
            if (num & 1) == 0 {
                positive_even += num;
            } else {
                positive_odd += num;
            }
        } else {
            num = -num;
            if (num & 1) == 0 {
                negative_even += num;
            } else {
                negative_odd += num;
            }
        }
    }
    println!("Positive Even: {}", positive_even);
    println!("Positive Odd:  {}", positive_odd);
    println!("Negative Even: {}", -negative_even);
    println!("Negative Odd:  {}", -negative_odd);
}
