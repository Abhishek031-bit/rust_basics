use std::io::{self, Write};

fn main() {
    print!("Enter temperature in celsius: ");
    io::stdout().flush().unwrap();
    let mut celsius = String::new();
    io::stdin()
        .read_line(&mut celsius)
        .expect("Failed to read line");
    let celsius: f32 = celsius.trim().parse().unwrap_or_default();
    let fahrenheit = (celsius * 1.8) + 32.0;
    println!("Celsius:    {}", celsius);
    println!("Fahrenheit: {}", fahrenheit);
}
