use std::io::{self, Write};

struct Student {
    name: String,
    mm: u8,
    scm: u8,
    comp: u8,
}

impl Student {
    fn new(name: String, mm: u8, scm: u8, comp: u8) -> Self {
        Student {
            name,
            mm,
            scm,
            comp,
        }
    }

    fn check(&self) -> String {
        if self.mm >= 90 && self.scm >= 90 && self.comp >= 90 {
            "Science with computer".to_string()
        } else {
            let avg = (self.mm as u16 + self.scm as u16 + self.comp as u16) / 3;
            if avg >= 90 {
                "Bio-Science".to_string()
            } else if avg >= 80 {
                "Commerce".to_string()
            } else {
                "Arts".to_string()
            }
        }
    }

    fn display(&self) {
        let eligibility = self.check();
        println!("Name: {}", self.name);
        println!("MM: {}", self.mm);
        println!("SCM: {}", self.scm);
        println!("Comp: {}", self.comp);
        println!("Result: {}", eligibility);
    }
}

fn main() {
    print!("Enter name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let name = name.trim().to_string();
    print!("Enter marks in maths: ");
    io::stdout().flush().unwrap();
    let mut mm = String::new();
    io::stdin().read_line(&mut mm).expect("Failed to read line");
    let mm: u8 = mm.trim().parse().unwrap_or_default();
    print!("Enter marks in science: ");
    io::stdout().flush().unwrap();
    let mut scm = String::new();
    io::stdin()
        .read_line(&mut scm)
        .expect("Failed to read line");
    let scm: u8 = scm.trim().parse().unwrap_or_default();
    print!("Enter marks in computer: ");
    io::stdout().flush().unwrap();
    let mut comp = String::new();
    io::stdin()
        .read_line(&mut comp)
        .expect("Failed to read line");
    let comp: u8 = comp.trim().parse().unwrap_or_default();
    let student = Student::new(name, mm, scm, comp);
    student.display();
}
