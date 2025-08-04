use std::io::{self, Write};

struct Pay {
    name: String,
    address: String,
    city: String,
    salary: f32,
}

impl Pay {
    fn new(name: String, address: String, city: String, salary: f32) -> Pay {
        Pay {
            name: name,
            address: address,
            city: city,
            salary: salary,
        }
    }

    fn output_data(&self) {
        println!("Name:    {}", self.name);
        println!("Address: {}", self.address);
        println!("City:    {}", self.city);
        println!("Salary:  {}", self.salary);
    }

    fn calculate(&self) {
        let da = 0.15 * self.salary;
        let hra = 0.1 * self.salary;
        let pf = 0.12 * self.salary;
        let gross = self.salary + da + hra;
        let net = gross - pf;
        println!("DA:      {}", da);
        println!("HRA:     {}", hra);
        println!("PF:      {}", pf);
        println!("Gross:   {}", gross);
        println!("Net:     {}", net);
    }
}

fn main() {
    print!("Enter name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    print!("Enter address: ");
    io::stdout().flush().unwrap();
    let mut address = String::new();
    io::stdin()
        .read_line(&mut address)
        .expect("Failed to read line");
    print!("Enter city: ");
    io::stdout().flush().unwrap();
    let mut city = String::new();
    io::stdin()
        .read_line(&mut city)
        .expect("Failed to read line");
    print!("Enter salary: ");
    io::stdout().flush().unwrap();
    let mut salary = String::new();
    io::stdin()
        .read_line(&mut salary)
        .expect("Failed to read line");
    let salary: f32 = salary.trim().parse().unwrap_or_default();
    let pay = Pay::new(
        name.trim().to_string(),
        address.trim().to_string(),
        city.trim().to_string(),
        salary,
    );
    pay.output_data();
    pay.calculate();
}
