#[path = "common/test_parser.rs"]
mod test_parser;

use test_parser::{Expectation, parse_test_suite};

#[test]
fn parser_single_test() {
    let input = "[test addition]\n(add 2 3)\n=> 5";

    let suite = parse_test_suite("arithmetic", input).unwrap();

    assert_eq!(suite.name, "arithmetic");
    assert_eq!(suite.cases.len(), 1);
    assert_eq!(suite.cases[0].name, "addition");
    assert_eq!(suite.cases[0].assertions.len(), 1);

    let assertion = &suite.cases[0].assertions[0];

    assert_eq!(assertion.expression, "(add 2 3)");
    assert_eq!(assertion.expectation, Expectation::Value("5".to_string()));
    assert_eq!(assertion.line_number, 2);
}

#[test]
fn parser_multiple_tests() {
    let input = "\
[test addition]
(add 2 3)
=> 5

[test subtraction]
(sub 10 3)
=> 7";

    let suite = parse_test_suite("arithmetic", input).unwrap();

    assert_eq!(suite.cases.len(), 2);
    assert_eq!(suite.cases[0].name, "addition");
    assert_eq!(suite.cases[1].name, "subtraction");
}

#[test]
fn parser_multiline_expression() {
    let input = "\
[test nested]
(add
    (mul 2 3)
    (sub 10 4))
=> 12";

    let suite = parse_test_suite("arithmetic", input).unwrap();

    assert_eq!(
        suite.cases[0].assertions[0].expression,
        "(add\n    (mul 2 3)\n    (sub 10 4))"
    );

    assert_eq!(
        suite.cases[0].assertions[0].expectation,
        Expectation::Value("12".to_string())
    );
}

#[test]
fn parser_expected_error() {
    let input = "\
[test invalid macro]
(identity)
!> Too few macro arguments";

    let suite = parse_test_suite("errors", input).unwrap();

    assert_eq!(
        suite.cases[0].assertions[0].expectation,
        Expectation::Error("Too few macro arguments".to_string())
    );
}

#[test]
fn parser_stateful_test() {
    let input = "\
[test assignment]
(set x 10)
=> 10

(set x 20)
=> 20

x
=> 20";

    let suite = parse_test_suite("variables", input).unwrap();

    assert_eq!(suite.cases.len(), 1);
    assert_eq!(suite.cases[0].assertions.len(), 3);
}

#[test]
fn parser_comments_and_blank_lines() {
    let input = "\
; Example suite

[test addition]

; Perform addition
(add 2 3)
=> 5

; End of suite";

    let suite = parse_test_suite("arithmetic", input).unwrap();

    assert_eq!(suite.cases.len(), 1);
    assert_eq!(suite.cases[0].assertions.len(), 1);
}

#[test]
fn parser_line_numbers() {
    let input = "\
; Comment
[test addition]

(add 2 3)
=> 5";

    let suite = parse_test_suite("arithmetic", input).unwrap();

    assert_eq!(suite.cases[0].assertions[0].line_number, 4);
}

#[test]
fn parser_error_missing_expectation() {
    let input = "[test addition]\n(add 2 3)";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Missing expectation"));
}

#[test]
fn parser_error_missing_expression() {
    let input = "[test addition]\n=> 5";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Expectation without expression"));
}

#[test]
fn parser_error_missing_header() {
    let input = "(add 2 3)\n=> 5";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Expression outside test case"));
}

#[test]
fn parser_error_invalid_header() {
    let input = "[test addition\n(add 2 3)\n=> 5";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Invalid test header"));
}

#[test]
fn parser_error_empty_test_name() {
    let input = "[test ]\n(add 2 3)\n=> 5";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Empty test name"));
}

#[test]
fn parser_error_empty_test_case() {
    let input = "[test empty]";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("contains no assertions"));
}

#[test]
fn parser_error_empty_suite() {
    let input = "; No tests";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("contains no test cases"));
}

#[test]
fn parser_error_unfinished_previous_test() {
    let input = "\
[test first]
(add 2 3)

[test second]
(sub 10 3)
=> 7";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Missing expectation"));
}

#[test]
fn parser_arithmetic_file() {
    let contents = include_str!("suites/arithmetic.test");

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    assert_eq!(suite.cases.len(), 10);

    let assertion_count: usize = suite.cases.iter().map(|case| case.assertions.len()).sum();

    assert_eq!(assertion_count, 12);
}

#[test]
fn parser_error_duplicate_name() {
    let input = "\
[test addition]
(add 2 3)
=> 5

[test addition]
(add 4 5)
=> 9";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Duplicate test name"));
}

#[test]
fn parser_error_empty_value_expectation() {
    let input = "\
[test empty value]
(add 2 3)
=>";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Empty expectation"));
}

#[test]
fn parser_error_empty_error_expectation() {
    let input = "\
[test empty error]
(div 10 0)
!>";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Empty expectation"));
}

#[test]
fn parser_error_empty_exact_expectation() {
    let input = "\
[test empty exact error]
(div 10 0)
!=>";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Empty expectation"));
}

#[test]
fn parser_error_malformed_header() {
    let input = "\
[test]
(add 2 3)
=> 5";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Invalid test header"));
}

#[test]
fn parser_exact_error_expectation() {
    let input = "\
[test invalid string]
\"hello
!=> Unterminated string";

    let suite = parse_test_suite("errors", input).unwrap();

    assert_eq!(
        suite.cases[0].assertions[0].expectation,
        Expectation::ExactError("Unterminated string".to_string())
    );
}

#[test]
fn parser_empty_string_value() {
    let input = "\
[test empty string]
\"\"
=> \"\"";

    let suite = parse_test_suite("strings", input).unwrap();

    assert_eq!(
        suite.cases[0].assertions[0].expectation,
        Expectation::Value("\"\"".to_string())
    );
}

#[test]
fn parser_setup_section() {
    let input = "\
[setup]
(set x 100)
=> 100

[test read variable]
x
=> 100";

    let suite = parse_test_suite("setup", input).unwrap();

    assert_eq!(suite.setup.len(), 1);
    assert_eq!(suite.cases.len(), 1);
    assert_eq!(suite.setup[0].expression, "(set x 100)");
}

#[test]
fn parser_multiple_setup_assertions() {
    let input = "\
[setup]
(set x 10)
=> 10

(set y 20)
=> 20

[test addition]
(add x y)
=> 30";

    let suite = parse_test_suite("setup", input).unwrap();

    assert_eq!(suite.setup.len(), 2);
    assert_eq!(suite.cases.len(), 1);
}

#[test]
fn parser_without_setup() {
    let input = "\
[test addition]
(add 2 3)
=> 5";

    let suite = parse_test_suite("arithmetic", input).unwrap();

    assert!(suite.setup.is_empty());
}

#[test]
fn parser_duplicate_setup() {
    let input = "\
[setup]
(set x 10)
=> 10

[setup]
(set y 20)
=> 20

[test addition]
(add x y)
=> 30";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Duplicate setup section"));
}

#[test]
fn parser_setup_after_test() {
    let input = "\
[test addition]
(add 2 3)
=> 5

[setup]
(set x 10)
=> 10";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Setup must appear before"));
}

#[test]
fn parser_empty_setup() {
    let input = "\
[setup]

[test addition]
(add 2 3)
=> 5";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Setup contains no assertions"));
}

#[test]
fn parser_setup_missing_expectation() {
    let input = "\
[setup]
(set x 10)

[test read variable]
x
=> 10";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("Missing expectation"));
}

#[test]
fn parser_setup_without_tests() {
    let input = "\
[setup]
(set x 10)
=> 10";

    let error = parse_test_suite("invalid", input).unwrap_err();

    assert!(error.contains("contains no test cases"));
}

#[test]
fn parser_output_single() {
    let suite = parse_test_suite("output", "[test print]\n(print 10)\n=> 10\n>> 10").unwrap();

    assert_eq!(
        suite.cases[0].assertions[0].expected_output,
        Some(vec!["10".to_string()])
    );
}

#[test]
fn parser_output_multiple() {
    let suite = parse_test_suite(
        "output",
        "[test print]\n(list (print 1) (print 2))\
         \n=> (1 2)\n>> 1\n>> 2",
    )
    .unwrap();

    assert_eq!(
        suite.cases[0].assertions[0].expected_output,
        Some(vec!["1".to_string(), "2".to_string(),])
    );
}

#[test]
fn parser_output_empty() {
    let suite = parse_test_suite("output", "[test silent]\n(add 2 3)\n=> 5\n>>!").unwrap();

    assert_eq!(
        suite.cases[0].assertions[0].expected_output,
        Some(Vec::new())
    );
}

#[test]
fn parser_output_unspecified() {
    let suite = parse_test_suite("output", "[test ordinary]\n1\n=> 1").unwrap();

    assert_eq!(suite.cases[0].assertions[0].expected_output, None);
}

#[test]
fn parser_output_without_assertion() {
    let result = parse_test_suite("output", "[test invalid]\n>> 10");

    assert!(result.is_err());
}

#[test]
fn parser_output_before_expectation() {
    let result = parse_test_suite("output", "[test invalid]\n(print 10)\n>> 10\n=> 10");

    assert!(result.is_err());
}

#[test]
fn parser_output_conflict() {
    let result = parse_test_suite("output", "[test invalid]\n1\n=> 1\n>>!\n>> 1");

    assert!(result.is_err());
}

#[test]
fn parser_output_after_error() {
    let suite = parse_test_suite(
        "output",
        "[test error]\n(list (print 1) (div 1 0))\
         \n!> Division by zero\n>> 1",
    )
    .unwrap();

    assert_eq!(
        suite.cases[0].assertions[0].expected_output,
        Some(vec!["1".to_string()])
    );
}

#[test]
fn parser_output_in_setup() {
    let suite = parse_test_suite(
        "output",
        "[setup]\n(print 10)\n=> 10\n>> 10\n\
         [test example]\n1\n=> 1",
    )
    .unwrap();

    assert_eq!(suite.setup[0].expected_output, Some(vec!["10".to_string()]));
}
