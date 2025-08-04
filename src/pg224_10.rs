use std::io::{self, Write};

fn main() {
    print!("Enter a number in decimal base: ");
    io::stdout().flush().unwrap();
    let mut decimal = String::new();
    io::stdin()
        .read_line(&mut decimal)
        .expect("Failed to read line");
    let decimal: u32 = decimal.trim().parse().unwrap_or_default();
    let binary = format!("{:b}", decimal);
    println!("Decimal: {}", decimal);
    println!("Binary:  {}", binary);
}
