mod router;

use std::io::{self, Write};

use router::{route, FieldElement, Operate};

fn main() {
    print_banner();


    loop {
        println!();
        println!("Available operations:");
        println!("1. add");
        println!("2. subtract");
        println!("3. gcd");
        println!("4. inverse");
        println!("5. exp");
        println!("6. exit");

        let choice = read_text("Choose an operation: ");

        let operation = match choice.as_str() {
            "1" | "add" => {
                let first = read_field_element("First field element");
                let second = read_field_element("Second field element");

                Operate::Add(first, second)
            }

            "2" | "subtract" => {
                let first = read_field_element("First field element");
                let second = read_field_element("Second field element");

                Operate::Subtract(first, second)
            }

            "3" | "gcd" => {
                let element = read_field_element("Field element");

                Operate::Gcd(element)
            }

            "4" | "inverse" => {
                let element = read_field_element("Field element");

                Operate::Inverse(element)
            }

            "5" | "exp" => {
                let base = read_field_element("Base field element");
                let exponent = read_field_element("Exponent field element");

                Operate::Exp(base, exponent)
            }

            "6" | "exit" => {
                println!("Goodbye!");
                break;
            }

            _ => {
                println!("Invalid operation. Please try again.");
                continue;
            }
        };

        match route(operation) {
            Ok(answer) => println!("Answer: {answer}"),
            Err(error) => println!("Error: {error:?}"),
        }
    }
}

fn read_text(message: &str) -> String {
    print!("{message}");

    io::stdout()
        .flush()
        .expect("Failed to display prompt");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_lowercase()
}

fn read_number(message: &str) -> i128 {
    loop {
        let input = read_text(message);

        match input.parse::<i128>() {
            Ok(number) => return number,

            Err(_) => {
                println!("Please enter a valid integer.");
            }
        }
    }
}

fn read_field_element(name: &str) -> FieldElement {
    println!();
    println!("{name}:");

    let value = read_number("Enter value: ");
    let modulus = read_number("Enter modulus: ");

    FieldElement { value, modulus }
}

fn print_banner() {
    println!(
        r#"
╔══════════════════════════════════════════════════╗
║                                                  ║
║       ███████╗██╗███╗   ██╗██╗████████╗███████╗ ║
║       ██╔════╝██║████╗  ██║██║╚══██╔══╝██╔════╝ ║
║       █████╗  ██║██╔██╗ ██║██║   ██║   █████╗   ║
║       ██╔══╝  ██║██║╚██╗██║██║   ██║   ██╔══╝   ║
║       ██║     ██║██║ ╚████║██║   ██║   ███████╗ ║
║       ╚═╝     ╚═╝╚═╝  ╚═══╝╚═╝   ╚═╝   ╚══════╝ ║
║                                                  ║
║              FINITE FIELD CALCULATOR             ║
║                                                  ║
╚══════════════════════════════════════════════════╝
"#
    );

    println!("Fast modular arithmetic from your terminal.");
    println!();
}