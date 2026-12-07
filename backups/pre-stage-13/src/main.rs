use sexpression::{
    Environment, SExpression, Token, eval, parse_expression, print_expression, tokenize,
};

use std::fs;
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("repl") {
        repl();
        return Ok(());
    }

    let tests = fs::read_to_string("test.txt")?;
    let expected = fs::read_to_string("expected.txt")?;

    let test_cases: Vec<&str> = tests.lines().collect();
    let expected_cases: Vec<&str> = expected.lines().collect();

    let mut results = String::new();
    let mut passed = 0;
    let total = test_cases.len();

    let mut rho: Environment = Vec::new();
    let mut local_stack = SExpression::Empty;

    if test_cases.len() != expected_cases.len() {
        return Err("Test and expected files have different line counts".into());
    }

    for (i, (input, expected_output)) in test_cases.iter().zip(expected_cases.iter()).enumerate() {
        let tokens = match tokenize(input) {
            Ok(tokens) => tokens,
            Err(error) => {
                results.push_str(&format!(
                    "Test {}: FAIL (tokenizer error: {})\n",
                    i + 1,
                    error
                ));
                continue;
            }
        };
        let mut position = 0;

        let result = parse_expression(&tokens, &mut position)
            .map_err(|error| error)
            .and_then(|expr| eval(&expr, &mut rho, &mut local_stack))
            .map(|expr| print_expression(&expr));

        match result {
            Ok(actual) if actual == *expected_output => {
                results.push_str(&format!("Test {}: PASS\n", i + 1));
                passed += 1;
            }
            Ok(actual) => {
                results.push_str(&format!(
                    "Test {}: FAIL (expected '{}', got '{}')\n",
                    i + 1,
                    expected_output,
                    actual
                ));
            }
            Err(error) => {
                results.push_str(&format!("Test {}: FAIL (parse error: {})\n", i + 1, error));
            }
        }
    }

    results.push_str(&format!("\n{}/{} tests passed\n", passed, total));
    fs::write("results.txt", results)?;

    Ok(())
}
