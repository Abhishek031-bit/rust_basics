const TERMS: i32 = 8;
fn main() {
    a();
    b();
    c();
    d();
    e();
    f();
    g();
    h();
    i();
    j();
}

fn a() {
    let mut num = 1;
    for _ in 1..=TERMS {
        print!("{} ", num);
        num = num * 10 + 1;
    }
    println!();
}

fn b() {
    let mut num = 12;
    for i in 1..=TERMS {
        print!("{} ", num);
        num = num * 10 + i + 2;
    }
    println!()
}

fn c() {
    for i in 1..=TERMS {
        print!("{} ", factorial(i as u32))
    }
    println!();
}

pub fn factorial(num: u32) -> u32 {
    let mut f: u32 = 1;
    for i in 2..=num {
        f *= i;
    }
    f
}

fn d() {
    let (mut n, mut inc) = (2, 3);
    for _ in 1..=TERMS {
        print!("{} ", n);
        n += inc;
        inc += 2;
    }
    println!();
}

fn e() {
    let mut n = 1;
    for _ in 1..=TERMS {
        print!("{} ", n);
        n *= 2;
    }
    println!();
}

fn f() {
    let (mut n, mut inc) = (1, 2);
    for _ in 1..=TERMS {
        print!("{} ", n);
        n += inc;
        inc += 4;
    }
    println!();
}

fn g() {
    let mut n = 0.3;
    for i in 1..=TERMS {
        print!("{:.*} ", i as usize, n);
        n += 0.3 / (10 as f64).powi(i);
    }
    println!();
}

fn h() {
    for i in 1..=TERMS {
        print!("{} ", (i * i * i) - 1);
    }
    println!();
}

fn i() {
    let (mut n, inc) = (0.5, 5.0);
    for i in 1..=TERMS {
        print!("{} ", n);
        n += inc * (10 as f32).powi(i - 1);
    }
    println!();
}

fn j() {
    let mut n;
    print!("1 ");
    for i in 2..=TERMS {
        n = 1 + i.pow(3);
        print!("{} ", n);
    }
    println!();
}
