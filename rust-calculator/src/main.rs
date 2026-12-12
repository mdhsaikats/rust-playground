
use std::io::{self, Write};

fn add(a: i32, b: i32) {
    println!("Result: {}\n", a + b);
}

fn sub(a: i32, b: i32) {
    println!("Result: {}\n", a - b);
}

fn mul(a: i32, b: i32) {
    println!("Result: {}\n", a * b);
}

fn div(a: i32, b: i32) {
    if b == 0 {
        println!("Cannot divide by zero!\n");
        return;
    }

    println!("Result: {}\n", a / b);
}

fn main() {
    println!("Welcome to RUST Calculator");

    loop {
        println!("\n1. Add");
        println!("2. Sub");
        println!("3. Mul");
        println!("4. Div");
        println!("0. Exit");

        print!("Enter your option: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read");

        let op: i32 = input.trim().parse().expect("Invalid number");

        if op == 0 {
            println!("Exiting calculator...");
            break;
        }

        if op < 1 || op > 4 {
            println!("Invalid option!");
            continue;
        }

        input.clear();

        print!("Enter your number 1: ");
        io::stdout().flush().unwrap();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read");

        let a: i32 = input.trim().parse().expect("Invalid number");

        input.clear();

        print!("Enter your number 2: ");
        io::stdout().flush().unwrap();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read");

        let b: i32 = input.trim().parse().expect("Invalid number");

        match op {
            1 => add(a, b),
            2 => sub(a, b),
            3 => mul(a, b),
            4 => div(a, b),
            _ => println!("Invalid option!"),
        }
    }
}
