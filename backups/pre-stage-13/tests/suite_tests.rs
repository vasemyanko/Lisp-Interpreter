mod common;

use common::test_parser::parse_test_suite;

use common::test_runner::{format_report, run_test_suite};

#[test]
fn suite_arithmetic() {
    let contents = include_str!("suites/arithmetic.test");

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_test_suite(&suite);

    let report = format_report(&result);

    println!("{}", report);

    assert!(result.passed(), "{}", report);
}

#[test]
fn runner_successful_assertions() {
    let contents = "\
[test arithmetic]
(add 2 3)
=> 5

(sub 10 3)
=> 7";

    let suite = parse_test_suite("success", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
    assert_eq!(result.total_cases(), 1);
    assert_eq!(result.passed_cases(), 1);
    assert_eq!(result.total_assertions(), 2);
    assert_eq!(result.passed_assertions(), 2);
    assert_eq!(result.failed_assertions(), 0);
}

#[test]
fn runner_failed_assertion() {
    let contents = "\
[test incorrect addition]
(add 2 3)
=> 100";

    let suite = parse_test_suite("failure", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.failed_cases(), 1);
    assert_eq!(result.failed_assertions(), 1);

    let failure = &result.cases[0].failures[0];

    assert_eq!(failure.line_number, 2);
    assert_eq!(failure.expression, "(add 2 3)");
    assert_eq!(failure.expected, "Value: 100");
    assert_eq!(failure.actual, "Value: 5");
}

#[test]
fn runner_continues_after_failure() {
    let contents = "\
[test mixed results]
(add 2 3)
=> 100

(add 4 5)
=> 9

(mul 2 3)
=> 6";

    let suite = parse_test_suite("mixed", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.total_assertions(), 3);
    assert_eq!(result.passed_assertions(), 2);
    assert_eq!(result.failed_assertions(), 1);
}

#[test]
fn runner_preserves_state() {
    let contents = "\
[test assignment]
(set x 10)
=> 10

(set x (add x 5))
=> 15

x
=> 15";

    let suite = parse_test_suite("state", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
    assert_eq!(result.passed_assertions(), 3);
}

#[test]
fn runner_isolates_test_cases() {
    let contents = "\
[test first]
(set x 100)
=> 100

[test second]
x
=> x";

    let suite = parse_test_suite("isolation", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
    assert_eq!(result.passed_cases(), 2);
}

#[test]
fn runner_expected_error() {
    let contents = "\
[test invalid string]
\"hello
!> Unterminated string";

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
}

#[test]
fn runner_incorrect_error_message() {
    let contents = "\
[test incorrect error]
\"hello
!> Completely different error";

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.failed_assertions(), 1);
}

#[test]
fn runner_unexpected_success() {
    let contents = "\
[test unexpected success]
(add 2 3)
!> Arithmetic error";

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.failed_assertions(), 1);
}

#[test]
fn runner_unexpected_error() {
    let contents = "\
[test unexpected error]
\"hello
=> 5";

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.failed_assertions(), 1);
}

#[test]
fn runner_exact_error_match() {
    let contents = "\
[test exact error]
\"hello
!=> Unterminated string";

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
}

#[test]
fn runner_exact_error_mismatch() {
    let contents = "\
[test partial error]
\"hello
!=> Unterminated";

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.failed_assertions(), 1);
}

#[test]
fn runner_substring_error_match() {
    let contents = "\
[test partial error]
\"hello
!> Unterminated";

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
}

#[test]
fn runner_exact_error_unexpected_success() {
    let contents = "\
[test unexpected success]
(add 2 3)
!=> Division by zero";

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.failed_assertions(), 1);
}

#[test]
fn suite_errors() {
    let contents = include_str!("suites/errors.test");

    let suite = parse_test_suite("errors", contents).unwrap();

    let result = run_test_suite(&suite);

    let report = format_report(&result);

    println!("{}", report);

    assert!(result.passed(), "{}", report);
}

#[test]
fn runner_setup_variables() {
    let contents = "\
[setup]
(set x 100)
=> 100

[test read variable]
x
=> 100";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
    assert_eq!(result.total_assertions(), 2);
    assert_eq!(result.passed_assertions(), 2);
}

#[test]
fn runner_setup_isolation() {
    let contents = "\
[setup]
(set x 100)
=> 100

[test modify variable]
(set x 200)
=> 200

[test original variable]
x
=> 100";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
    assert_eq!(result.passed_cases(), 2);
    assert_eq!(result.passed_assertions(), 4);
}

#[test]
fn runner_setup_functions() {
    let contents = "\
[setup]
(def square (x) (mul x x))
=> (function (x) (mul x x))

[test positive]
(square 5)
=> 25

[test negative]
(square -5)
=> 25";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
    assert_eq!(result.passed_assertions(), 4);
}

#[test]
fn runner_setup_failure() {
    let contents = "\
[setup]
(set x 100)
=> 999

[test read variable]
x
=> 100";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.failed_assertions(), 1);
    assert_eq!(result.skipped_assertions(), 1);
    assert_eq!(result.passed_assertions(), 0);
}

#[test]
fn runner_setup_skips_remaining_setup() {
    let contents = "\
[setup]
(set x 100)
=> 999

(set y 200)
=> 200

[test addition]
(add x y)
=> 300";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(!result.passed());
    assert_eq!(result.total_assertions(), 3);
    assert_eq!(result.failed_assertions(), 1);
    assert_eq!(result.skipped_assertions(), 2);
}

#[test]
fn runner_setup_expected_error() {
    let contents = "\
[setup]
\"hello
!=> Unterminated string

(set x 100)
=> 100

[test read variable]
x
=> 100";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    assert!(result.passed());
    assert_eq!(result.passed_assertions(), 3);
}

#[test]
fn runner_setup_assertion_accounting() {
    let contents = "\
[setup]
(set x 100)
=> 100

(set y 200)
=> 999

[test addition]
(add x y)
=> 300";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    assert_eq!(result.total_assertions(), 3);
    assert_eq!(result.passed_assertions(), 1);
    assert_eq!(result.failed_assertions(), 1);
    assert_eq!(result.skipped_assertions(), 1);

    assert_eq!(
        result.total_assertions(),
        result.passed_assertions() + result.failed_assertions() + result.skipped_assertions()
    );
}

#[test]
fn suite_setup() {
    let contents = include_str!("suites/setup.test");

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    let report = format_report(&result);

    println!("{}", report);

    assert!(result.passed(), "{}", report);

    assert_eq!(result.total_cases(), 12);
    assert_eq!(result.total_assertions(), 64);
    assert_eq!(result.skipped_assertions(), 0);
}

#[test]
fn suite_legacy() {
    let contents = include_str!("suites/legacy.test");

    let suite = parse_test_suite("legacy", contents).unwrap();

    assert!(suite.setup.is_empty());
    assert_eq!(suite.cases.len(), 1);
    assert_eq!(suite.cases[0].assertions.len(), 929);

    let result = run_test_suite(&suite);

    let report = format_report(&result);

    println!("{}", report);

    assert!(result.passed(), "{}", report);

    assert_eq!(result.total_assertions(), 929);
    assert_eq!(result.passed_assertions(), 929);
    assert_eq!(result.failed_assertions(), 0);
    assert_eq!(result.skipped_assertions(), 0);
}

#[test]
fn legacy_migration_integrity() {
    let original_tests = include_str!("../test.txt");

    let original_expected = include_str!("../expected.txt");

    let migrated = include_str!("suites/legacy.test");

    let suite = parse_test_suite("legacy", migrated).unwrap();

    let tests: Vec<&str> = original_tests.lines().collect();

    let expected: Vec<&str> = original_expected.lines().collect();

    assert_eq!(tests.len(), 929);
    assert_eq!(expected.len(), 929);
    assert_eq!(suite.cases.len(), 1);

    let assertions = &suite.cases[0].assertions;

    assert_eq!(assertions.len(), 929);

    for (index, assertion) in assertions.iter().enumerate() {
        assert_eq!(
            assertion.expression.as_str(),
            tests[index],
            "Expression mismatch at legacy test {}",
            index + 1
        );

        assert_eq!(
            assertion.expectation,
            common::test_parser::Expectation::Value(expected[index].to_string()),
            "Expectation mismatch at legacy test {}",
            index + 1
        );
    }
}

fn execute_suite(name: &str, contents: &str) {
    let suite = parse_test_suite(name, contents)
        .unwrap_or_else(|error| panic!("Could not parse suite '{}': {}", name, error));

    let result = run_test_suite(&suite);
    let report = format_report(&result);

    println!("{}", report);

    assert!(result.passed(), "{}", report);
}

macro_rules! register_suite {
    ($test_name:ident, $suite_name:literal, $path:literal) => {
        #[test]
        fn $test_name() {
            execute_suite($suite_name, include_str!($path));
        }
    };
}

register_suite!(suite_parser, "parser", "suites/parser.test");

register_suite!(suite_lists, "lists", "suites/lists.test");

register_suite!(suite_predicates, "predicates", "suites/predicates.test");

register_suite!(suite_variables, "variables", "suites/variables.test");

register_suite!(
    suite_control_flow,
    "control_flow",
    "suites/control_flow.test"
);

register_suite!(suite_functions, "functions", "suites/functions.test");

register_suite!(suite_strings, "strings", "suites/strings.test");

register_suite!(suite_scoping, "scoping", "suites/scoping.test");

register_suite!(suite_closures, "closures", "suites/closures.test");

register_suite!(
    suite_higher_order,
    "higher_order",
    "suites/higher_order.test"
);

register_suite!(suite_macros, "macros", "suites/macros.test");

register_suite!(suite_integration, "integration", "suites/integration.test");

#[test]
fn reporting_identical_strings() {
    use common::test_runner::first_difference;

    assert_eq!(first_difference("hello", "hello"), None);
}

#[test]
fn reporting_first_character_difference() {
    use common::test_runner::first_difference;

    assert_eq!(first_difference("abc", "xbc"), Some(1));
}

#[test]
fn reporting_middle_character_difference() {
    use common::test_runner::first_difference;

    assert_eq!(first_difference("abc", "axc"), Some(2));
}

#[test]
fn reporting_missing_character() {
    use common::test_runner::first_difference;

    assert_eq!(first_difference("abc", "ab"), Some(3));
}

#[test]
fn reporting_extra_character() {
    use common::test_runner::first_difference;

    assert_eq!(first_difference("ab", "abc"), Some(3));
}

#[test]
fn reporting_empty_strings() {
    use common::test_runner::first_difference;

    assert_eq!(first_difference("", ""), None);

    assert_eq!(first_difference("", "a"), Some(1));
}

#[test]
fn reporting_unicode_difference() {
    use common::test_runner::first_difference;

    assert_eq!(first_difference("café", "cafe"), Some(4));
}

#[test]
fn reporting_visible_spaces() {
    use common::test_runner::visible_whitespace;

    assert_eq!(visible_whitespace("a b "), "a·b·");
}

#[test]
fn reporting_visible_control_characters() {
    use common::test_runner::visible_whitespace;

    assert_eq!(visible_whitespace("a\tb\nc\r"), "a\\tb\\nc\\r");
}

#[test]
fn reporting_visible_backslash() {
    use common::test_runner::visible_whitespace;

    assert_eq!(visible_whitespace("a\\b"), "a\\\\b");
}

#[test]
fn reporting_assertion_number() {
    let contents = "\
[test arithmetic]
(add 2 3)
=> 5

(add 4 5)
=> 999";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_test_suite(&suite);

    let failure = &result.cases[0].failures[0];

    assert_eq!(failure.assertion_number, 2);
}

#[test]
fn reporting_source_location() {
    let contents = "\
[test addition]
(add 2 3)
=> 999";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_test_suite(&suite);
    let report = format_report(&result);

    assert!(report.contains("tests/suites/arithmetic.test:2"));
}

#[test]
fn reporting_difference_position() {
    let contents = "\
[test incorrect result]
(list 1 2 3)
=> (1 9 3)";

    let suite = parse_test_suite("lists", contents).unwrap();

    let result = run_test_suite(&suite);
    let report = format_report(&result);

    assert!(report.contains("First difference: character 4"));
}

#[test]
fn reporting_success_summary() {
    let contents = "\
[test addition]
(add 2 3)
=> 5";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_test_suite(&suite);
    let report = format_report(&result);

    assert!(report.contains("RESULT: PASSED"));
    assert!(report.contains("100.00%"));
}

#[test]
fn reporting_failure_summary() {
    let contents = "\
[test addition]
(add 2 3)
=> 999";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_test_suite(&suite);
    let report = format_report(&result);

    assert!(report.contains("RESULT: FAILED"));
}

#[test]
fn reporting_multiline_expression() {
    let contents = "\
[test multiline]
(add
    2
    3)
=> 999";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_test_suite(&suite);
    let report = format_report(&result);

    assert!(report.contains("Expression:"));
    assert!(report.contains("    (add\n"));
    assert!(report.contains("        2\n"));
    assert!(report.contains("        3)\n"));
}

#[test]
fn reporting_full_pass_rate() {
    let contents = "\
[test addition]
(add 2 3)
=> 5";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_test_suite(&suite);

    assert_eq!(result.case_pass_rate(), 100.0);
    assert_eq!(result.assertion_pass_rate(), 100.0);
}

#[test]
fn reporting_partial_pass_rate() {
    let contents = "\
[test first]
(add 2 3)
=> 5

[test second]
(add 4 5)
=> 999";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_test_suite(&suite);

    assert_eq!(result.case_pass_rate(), 50.0);
    assert_eq!(result.assertion_pass_rate(), 50.0);
}

#[test]
fn reporting_skipped_pass_rate() {
    let contents = "\
[setup]
(set x 10)
=> 10

(set y 20)
=> 999

[test addition]
(add x y)
=> 30

x
=> 10";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    assert_eq!(result.total_assertions(), 4);
    assert_eq!(result.passed_assertions(), 1);
    assert_eq!(result.failed_assertions(), 1);
    assert_eq!(result.skipped_assertions(), 2);

    assert_eq!(result.assertion_pass_rate(), 25.0);
    assert_eq!(result.case_pass_rate(), 0.0);
}

#[test]
fn reporting_setup_failure_identifier() {
    let contents = "\
[setup]
(set x 10)
=> 10

(set y 20)
=> 999

[test addition]
(add x y)
=> 30";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_test_suite(&suite);

    let failure = &result.cases[0].failures[0];

    assert_eq!(failure.test_name, "addition [setup]");

    assert_eq!(failure.assertion_number, 2);
}

#[test]
fn filtering_single_case() {
    use common::test_runner::run_filtered_suite;

    let contents = "\
[test addition]
(add 2 3)
=> 5

[test multiplication]
(mul 2 3)
=> 6";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_filtered_suite(&suite, Some("addition"));

    assert_eq!(result.total_cases(), 1);
    assert_eq!(result.cases[0].name, "addition");
    assert!(result.passed());
}

#[test]
fn filtering_multiple_cases() {
    use common::test_runner::run_filtered_suite;

    let contents = "\
[test addition positive]
(add 2 3)
=> 5

[test addition negative]
(add -2 -3)
=> -5

[test multiplication]
(mul 2 3)
=> 6";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_filtered_suite(&suite, Some("addition"));

    assert_eq!(result.total_cases(), 2);
    assert_eq!(result.passed_cases(), 2);
}

#[test]
fn filtering_case_insensitive() {
    use common::test_runner::run_filtered_suite;

    let contents = "\
[test addition]
(add 2 3)
=> 5";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_filtered_suite(&suite, Some("ADDITION"));

    assert_eq!(result.total_cases(), 1);
}

#[test]
fn filtering_no_matches() {
    use common::test_runner::run_filtered_suite;

    let contents = "\
[test addition]
(add 2 3)
=> 5";

    let suite = parse_test_suite("arithmetic", contents).unwrap();

    let result = run_filtered_suite(&suite, Some("unknown"));

    assert_eq!(result.total_cases(), 0);
    assert_eq!(result.total_assertions(), 0);
}

#[test]
fn filtering_preserves_setup() {
    use common::test_runner::run_filtered_suite;

    let contents = "\
[setup]
(set x 100)
=> 100

[test first]
x
=> 100

[test second]
(add x 50)
=> 150";

    let suite = parse_test_suite("setup", contents).unwrap();

    let result = run_filtered_suite(&suite, Some("second"));

    assert_eq!(result.total_cases(), 1);
    assert_eq!(result.total_assertions(), 2);
    assert!(result.passed());
}

#[test]
fn filtering_disabled() {
    use common::test_runner::run_filtered_suite;

    let contents = "\
[test first]
1
=> 1

[test second]
2
=> 2";

    let suite = parse_test_suite("example", contents).unwrap();

    let result = run_filtered_suite(&suite, None);

    assert_eq!(result.total_cases(), 2);
}

#[test]
fn timing_collects_cases() {
    use common::test_runner::slowest_cases;

    let suite = parse_test_suite(
        "example",
        "[test first]\n1\n=> 1\n\
         [test second]\n2\n=> 2",
    )
    .unwrap();

    let results = vec![run_test_suite(&suite)];

    let entries = slowest_cases(&results, 10);

    assert_eq!(entries.len(), 2);
}

#[test]
fn timing_respects_limit() {
    use common::test_runner::slowest_cases;

    let suite = parse_test_suite(
        "example",
        "[test first]\n1\n=> 1\n\
         [test second]\n2\n=> 2",
    )
    .unwrap();

    let results = vec![run_test_suite(&suite)];

    assert_eq!(slowest_cases(&results, 1).len(), 1);
}

#[test]
fn timing_zero_limit() {
    use common::test_runner::slowest_cases;

    let suite = parse_test_suite("example", "[test first]\n1\n=> 1").unwrap();

    let results = vec![run_test_suite(&suite)];

    assert!(slowest_cases(&results, 0).is_empty());
}

#[test]
fn timing_sorted_descending() {
    use common::test_runner::{CaseResult, SuiteResult, slowest_cases};
    use std::time::Duration;

    let result = SuiteResult {
        name: "example".to_string(),
        duration: Duration::from_millis(35),
        cases: vec![
            CaseResult {
                name: "fast".to_string(),
                total_assertions: 1,
                passed_assertions: 1,
                skipped_assertions: 0,
                failures: Vec::new(),
                duration: Duration::from_millis(5),
            },
            CaseResult {
                name: "slow".to_string(),
                total_assertions: 1,
                passed_assertions: 1,
                skipped_assertions: 0,
                failures: Vec::new(),
                duration: Duration::from_millis(30),
            },
        ],
    };

    let entries = slowest_cases(&[result], 2);

    assert_eq!(entries[0].case_name, "slow");
    assert_eq!(entries[1].case_name, "fast");
}

#[test]
fn timing_report_contains_case() {
    use common::test_runner::format_timing_report;

    let suite = parse_test_suite("example", "[test addition]\n(add 2 3)\n=> 5").unwrap();

    let results = vec![run_test_suite(&suite)];

    let report = format_timing_report(&results, 10);

    assert!(report.contains("SLOWEST TEST CASES"));
    assert!(report.contains("example::addition"));
}
