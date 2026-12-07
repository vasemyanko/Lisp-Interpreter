#[allow(dead_code)]
pub mod test_parser;

#[allow(dead_code)]
pub mod test_runner;

use sexpression::{Environment, SExpression, eval, parse_expression, print_expression, tokenize};
use sexpression::{begin_output_capture, end_output_capture};

#[derive(Debug)]
pub struct EvaluationResult {
    pub value: Result<String, String>,
    pub output: Vec<String>,
}

pub struct TestSession {
    rho: Environment,
    local_stack: SExpression,
}

impl TestSession {
    pub fn new() -> Self {
        Self {
            rho: Vec::new(),
            local_stack: SExpression::Empty,
        }
    }

    pub fn evaluate(&mut self, input: &str) -> Result<String, String> {
        let tokens = tokenize(input)?;
        let mut position = 0;

        let expression = parse_expression(&tokens, &mut position)?;

        if position != tokens.len() {
            return Err("Unexpected trailing tokens".to_string());
        }

        let result = eval(&expression, &mut self.rho, &mut self.local_stack)?;

        Ok(print_expression(&result))
    }

    pub fn expect(&mut self, input: &str, expected: &str) {
        match self.evaluate(input) {
            Ok(actual) => {
                assert_eq!(
                    actual, expected,
                    "\nExpression: {}\nExpected: {}\nActual: {}",
                    input, expected, actual,
                );
            }

            Err(error) => {
                panic!(
                    "\nExpression: {}\nExpected: {}\nError: {}",
                    input, expected, error,
                );
            }
        }
    }

    pub fn expect_error(&mut self, input: &str) {
        if let Ok(actual) = self.evaluate(input) {
            panic!(
                "\nExpression: {}\nExpected: an error\nActual: {}",
                input, actual,
            );
        }
    }

    pub fn evaluate_with_output(&mut self, input: &str) -> EvaluationResult {
        begin_output_capture();

        let value = self.evaluate(input);

        let output = end_output_capture();

        EvaluationResult { value, output }
    }
}
