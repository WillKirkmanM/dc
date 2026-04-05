use std::io::{self, Write};

fn main() {
    // The stack holds our numbers. f64 is used here for simplicity and division support,
    // though a true 'bc' or 'dc' clone would use arbitrary-precision integers/decimals.
    let mut stack: Vec<f64> = Vec::new();
    let stdin = io::stdin();
    let mut input = String::new();

    // A helper macro to cleanly pop two items off the stack, ensuring correct order (a, b).
    // If the stack underflows, it prints an error and skips the operation.
    macro_rules! pop_two {
        ($stack:expr) => {
            if $stack.len() < 2 {
                eprintln!("dc: stack empty");
                continue;
            } else {
                let b = $stack.pop().unwrap();
                let a = $stack.pop().unwrap();
                (a, b)
            }
        };
    }

    println!("dc started. Type 'q' to quit.");

    loop {
        input.clear();
        print!("> ");
        io::stdout().flush().unwrap(); // Ensure the prompt prints before input

        if stdin.read_line(&mut input).unwrap() == 0 {
            break; // Exit on EOF (Ctrl+D)
        }

        for token in input.split_whitespace() {
            match token {
                // Arithmetic Operations
                "+" => {
                    let (a, b) = pop_two!(stack);
                    stack.push(a + b);
                }
                "-" => {
                    let (a, b) = pop_two!(stack);
                    stack.push(a - b);
                }
                "*" => {
                    let (a, b) = pop_two!(stack);
                    stack.push(a * b);
                }
                "/" => {
                    let (a, b) = pop_two!(stack);
                    if b == 0.0 {
                        eprintln!("dc: divide by zero");
                        // Restore the stack if division fails
                        stack.push(a);
                        stack.push(b);
                    } else {
                        stack.push(a / b);
                    }
                }
                "%" => {
                    let (a, b) = pop_two!(stack);
                    if b == 0.0 {
                        eprintln!("dc: remainder by zero");
                        stack.push(a);
                        stack.push(b);
                    } else {
                        stack.push(a % b);
                    }
                }
                "^" => {
                    let (a, b) = pop_two!(stack);
                    stack.push(a.powf(b));
                }

                // Stack Commands
                "p" => {
                    // Print top of stack without popping
                    if let Some(val) = stack.last() {
                        println!("{}", val);
                    } else {
                        eprintln!("dc: stack empty");
                    }
                }
                "f" => {
                    // Print the entire stack from top to bottom
                    for val in stack.iter().rev() {
                        println!("{}", val);
                    }
                }
                "c" => {
                    // Clear the stack
                    stack.clear();
                }
                "d" => {
                    // Duplicate the top value
                    if let Some(&val) = stack.last() {
                        stack.push(val);
                    } else {
                        eprintln!("dc: stack empty");
                    }
                }
                "q" => {
                    // Quit
                    return;
                }

                // Value parsing
                _ => {
                    // dc uses '_' for negative numbers instead of '-'
                    // We will parse both '-' and '_' as negatives for convenience.
                    let clean_token = token.replace('_', "-");
                    
                    if let Ok(num) = clean_token.parse::<f64>() {
                        stack.push(num);
                    } else {
                        eprintln!("dc: unimplemented or invalid token '{}'", token);
                    }
                }
            }
        }
    }
}