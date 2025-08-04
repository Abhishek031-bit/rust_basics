use std::{
    f32::consts::PI,
    io::{self, Write},
    process::exit,
};

fn main() {
    print!("Enter radius of circle: ");
    io::stdout().flush().unwrap();
    let mut radius = String::new();
    io::stdin()
        .read_line(&mut radius)
        .expect("Failed to read line");
    let radius: f32 = radius.trim().parse().unwrap_or_default();
    if radius == 0.0 {
        exit(0);
    }
    let circumference = 2.0 * PI * radius;
    let area = PI * radius * radius;
    println!("Radius: {}", radius);
    println!("Circumference: {}", circumference);
    println!("Area: {}", area);
}
