#[derive(Debug, PartialEq, Clone)]
pub enum Expectation {
    Value(String),
    Error(String),
    ExactError(String),
}

#[derive(Debug, PartialEq, Clone)]
pub struct TestAssertion {
    pub expression: String,
    pub expectation: Expectation,
    pub line_number: usize,
    pub expected_output: Option<Vec<String>>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct TestCase {
    pub name: String,
    pub assertions: Vec<TestAssertion>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct TestSuite {
    pub name: String,
    pub setup: Vec<TestAssertion>,
    pub cases: Vec<TestCase>,
}

pub fn parse_test_suite(name: &str, contents: &str) -> Result<TestSuite, String> {
    let mut suite = TestSuite {
        name: name.to_string(),
        setup: Vec::new(),
        cases: Vec::new(),
    };

    let mut current_case: Option<TestCase> = None;
    let mut expression = String::new();
    let mut expression_line = 0;
    let mut in_setup = false;
    let mut setup_seen = false;

    for (index, raw_line) in contents.lines().enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim();

        // Ignore blank lines and comments.
        if line.is_empty() || line.starts_with(';') {
            continue;
        }

        // Start the suite setup section.
        if line == "[setup]" {
            if !expression.is_empty() {
                return Err(format!("Line {}: Missing expectation", expression_line));
            }

            if setup_seen {
                return Err(format!("Line {}: Duplicate setup section", line_number));
            }

            if current_case.is_some() || !suite.cases.is_empty() {
                return Err(format!(
                    "Line {}: Setup must appear before test cases",
                    line_number
                ));
            }

            setup_seen = true;
            in_setup = true;

            continue;
        }

        // Start a new named test.
        if line.starts_with("[test ") {
            if !line.ends_with(']') {
                return Err(format!("Line {}: Invalid test header", line_number));
            }

            if !expression.is_empty() {
                return Err(format!("Line {}: Missing expectation", expression_line));
            }

            if in_setup && suite.setup.is_empty() {
                return Err(format!(
                    "Line {}: Setup contains no assertions",
                    line_number
                ));
            }

            in_setup = false;

            if let Some(case) = current_case.take() {
                if case.assertions.is_empty() {
                    return Err(format!("Test '{}' contains no assertions", case.name));
                }

                suite.cases.push(case);
            }

            let test_name = line[6..line.len() - 1].trim();

            if test_name.is_empty() {
                return Err(format!("Line {}: Empty test name", line_number));
            }

            if suite.cases.iter().any(|case| case.name == test_name) {
                return Err(format!(
                    "Line {}: Duplicate test name '{}'",
                    line_number, test_name
                ));
            }

            current_case = Some(TestCase {
                name: test_name.to_string(),
                assertions: Vec::new(),
            });

            continue;
        }

        // Validate malformed headers.
        if line == "[test]" || line.starts_with("[test\t") {
            return Err(format!("Line {}: Invalid test header", line_number));
        }

        if line == ">>!" || line.starts_with(">>") {
            if !expression.is_empty() {
                return Err(format!(
                    "Line {}: Output directive before expectation",
                    line_number
                ));
            }

            let assertion = if in_setup {
                suite.setup.last_mut()
            } else {
                current_case
                    .as_mut()
                    .and_then(|case| case.assertions.last_mut())
            };

            let assertion = assertion.ok_or_else(|| {
                format!("Line {}: Output directive without assertion", line_number)
            })?;

            if line == ">>!" {
                if assertion.expected_output.is_some() {
                    return Err(format!(
                        "Line {}: Conflicting output directives",
                        line_number
                    ));
                }

                assertion.expected_output = Some(Vec::new());
            } else {
                let output = line.strip_prefix(">>").unwrap().trim().to_string();

                if matches!(
                    &assertion.expected_output,
                    Some(values) if values.is_empty()
                ) {
                    return Err(format!(
                        "Line {}: Conflicting output directives",
                        line_number
                    ));
                }

                assertion
                    .expected_output
                    .get_or_insert_with(Vec::new)
                    .push(output);
            }

            continue;
        }

        let expectation = if let Some(value) = line.strip_prefix("=>") {
            Some(Expectation::Value(value.trim().to_string()))
        } else if let Some(error) = line.strip_prefix("!=>") {
            Some(Expectation::ExactError(error.trim().to_string()))
        } else if let Some(error) = line.strip_prefix("!>") {
            Some(Expectation::Error(error.trim().to_string()))
        } else {
            None
        };

        if let Some(expectation) = expectation {
            let expected_text = match &expectation {
                Expectation::Value(value) => value,
                Expectation::Error(error) => error,
                Expectation::ExactError(error) => error,
            };

            if expected_text.is_empty() {
                return Err(format!("Line {}: Empty expectation", line_number));
            }

            if expression.is_empty() {
                return Err(format!(
                    "Line {}: Expectation without expression",
                    line_number
                ));
            }

            let assertion = TestAssertion {
                expression: std::mem::take(&mut expression),
                expectation,
                line_number: expression_line,
                expected_output: None,
            };

            if in_setup {
                suite.setup.push(assertion);
            } else {
                let case = current_case
                    .as_mut()
                    .ok_or_else(|| format!("Line {}: Assertion outside test case", line_number))?;

                case.assertions.push(assertion);
            }

            continue;
        }

        // Expressions must belong to a named test.
        if current_case.is_none() && !in_setup {
            return Err(format!(
                "Line {}: Expression outside test case",
                line_number
            ));
        }

        // Accumulate multiline expressions.
        if expression.is_empty() {
            expression_line = line_number;
        } else {
            expression.push('\n');
        }

        expression.push_str(raw_line);
    }

    // Detect unfinished assertions.
    if !expression.is_empty() {
        return Err(format!("Line {}: Missing expectation", expression_line));
    }

    // Save the final test case.
    if let Some(case) = current_case {
        if case.assertions.is_empty() {
            return Err(format!("Test '{}' contains no assertions", case.name));
        }

        suite.cases.push(case);
    }

    if setup_seen && suite.setup.is_empty() {
        return Err("Setup contains no assertions".to_string());
    }

    if suite.cases.is_empty() {
        return Err("Test suite contains no test cases".to_string());
    }

    Ok(suite)
}
