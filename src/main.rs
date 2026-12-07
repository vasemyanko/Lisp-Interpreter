use sexpression::{
    Environment, SExpression, Token, eval, parse_expression, print_expression, tokenize,
};

use std::io::{self, Write};

fn repl() {
    println!("Lisp Interpreter");
    println!("Type exit to quit.");

    let mut rho: Environment = Vec::new();
    let mut local_stack = SExpression::Empty;
    let mut buffer = String::new();

    loop {
        if buffer.is_empty() {
            print!("Lisp> ");
        } else {
            print!("....> ");
        }

        io::stdout().flush().unwrap();

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                println!("Error: {error}");
                break;
            }
        }

        let input = input.trim();

        if input == "exit" {
            break;
        }

        if input.is_empty() {
            continue;
        }

        buffer.push_str(input);
        buffer.push('\n');

        let tokens = match tokenize(&buffer) {
            Ok(tokens) => tokens,
            Err(error) => {
                println!("Error: {error}");
                buffer.clear();
                continue;
            }
        };

        if tokens.is_empty() {
            buffer.clear();
            continue;
        }

        let mut balance = 0;

        for token in &tokens {
            match token {
                Token::LeftParen => balance += 1,
                Token::RightParen => balance -= 1,
                _ => {}
            }

            if balance < 0 {
                break;
            }
        }

        if balance < 0 {
            println!("Error: Unexpected closing parenthesis");
            buffer.clear();
            continue;
        }

        if balance > 0 {
            continue;
        }

        buffer.clear();

        let mut position = 0;

        let result = parse_expression(&tokens, &mut position)
            .and_then(|expr| eval(&expr, &mut rho, &mut local_stack))
            .map(|expr| print_expression(&expr));

        match result {
            Ok(output) => println!("{output}"),
            Err(error) => println!("Error: {error}"),
        }
    }
}

fn main() {
    repl();
}
