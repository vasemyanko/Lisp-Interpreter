use std::time::{Duration, Instant};

use super::TestSession;

use super::test_parser::{Expectation, TestAssertion, TestSuite};

#[derive(Debug)]
pub struct AssertionFailure {
    pub test_name: String,
    pub assertion_number: usize,
    pub line_number: usize,
    pub expression: String,
    pub expected: String,
    pub actual: String,
}

#[derive(Debug)]
pub struct CaseResult {
    pub name: String,
    pub total_assertions: usize,
    pub passed_assertions: usize,
    pub skipped_assertions: usize,
    pub failures: Vec<AssertionFailure>,
    pub duration: Duration,
}

#[derive(Debug)]
pub struct SuiteResult {
    pub name: String,
    pub cases: Vec<CaseResult>,
    pub duration: Duration,
}

impl CaseResult {
    pub fn passed(&self) -> bool {
        self.failures.is_empty()
    }
}

impl SuiteResult {
    pub fn total_cases(&self) -> usize {
        self.cases.len()
    }

    pub fn passed_cases(&self) -> usize {
        self.cases.iter().filter(|case| case.passed()).count()
    }

    pub fn failed_cases(&self) -> usize {
        self.total_cases() - self.passed_cases()
    }

    pub fn total_assertions(&self) -> usize {
        self.cases.iter().map(|case| case.total_assertions).sum()
    }

    pub fn passed_assertions(&self) -> usize {
        self.cases.iter().map(|case| case.passed_assertions).sum()
    }

    pub fn failed_assertions(&self) -> usize {
        self.cases.iter().map(|case| case.failures.len()).sum()
    }

    pub fn skipped_assertions(&self) -> usize {
        self.cases.iter().map(|case| case.skipped_assertions).sum()
    }

    pub fn passed(&self) -> bool {
        self.failed_cases() == 0
    }

    pub fn assertion_pass_rate(&self) -> f64 {
        let total = self.total_assertions();

        if total == 0 {
            return 0.0;
        }

        self.passed_assertions() as f64 / total as f64 * 100.0
    }

    pub fn case_pass_rate(&self) -> f64 {
        let total = self.total_cases();

        if total == 0 {
            return 0.0;
        }

        self.passed_cases() as f64 / total as f64 * 100.0
    }
}

pub fn run_test_suite(suite: &TestSuite) -> SuiteResult {
    run_filtered_suite(suite, None)
}

pub fn run_filtered_suite(suite: &TestSuite, filter: Option<&str>) -> SuiteResult {
    let suite_start = Instant::now();

    let mut results = Vec::new();

    for case in &suite.cases {
        if let Some(pattern) = filter {
            if !case.name.to_lowercase().contains(&pattern.to_lowercase()) {
                continue;
            }
        }

        let case_start = Instant::now();

        let mut session = TestSession::new();

        let mut result = CaseResult {
            name: case.name.clone(),
            total_assertions: suite.setup.len() + case.assertions.len(),
            passed_assertions: 0,
            skipped_assertions: 0,
            failures: Vec::new(),
            duration: Duration::ZERO,
        };

        // Execute setup assertions first.
        for (index, assertion) in suite.setup.iter().enumerate() {
            let setup_name = format!("{} [setup]", case.name);

            match execute_assertion(&mut session, assertion, &setup_name, index + 1) {
                None => {
                    result.passed_assertions += 1;
                }

                Some(failure) => {
                    result.failures.push(failure);

                    result.skipped_assertions =
                        suite.setup.len() - index - 1 + case.assertions.len();

                    break;
                }
            }
        }

        // Execute the named test only if setup succeeded.
        if result.failures.is_empty() {
            for (index, assertion) in case.assertions.iter().enumerate() {
                match execute_assertion(&mut session, assertion, &case.name, index + 1) {
                    None => {
                        result.passed_assertions += 1;
                    }

                    Some(failure) => {
                        result.failures.push(failure);
                    }
                }
            }
        }

        result.duration = case_start.elapsed();

        results.push(result);
    }

    SuiteResult {
        name: suite.name.clone(),
        cases: results,
        duration: suite_start.elapsed(),
    }
}

fn execute_assertion(
    session: &mut TestSession,
    assertion: &TestAssertion,
    test_name: &str,
    assertion_number: usize,
) -> Option<AssertionFailure> {
    let actual = session.evaluate(&assertion.expression);

    let passed = match (&assertion.expectation, &actual) {
        (Expectation::Value(expected), Ok(value)) => expected == value,

        (Expectation::Error(expected), Err(error)) => error.contains(expected),

        (Expectation::ExactError(expected), Err(error)) => expected == error,

        _ => false,
    };

    if passed {
        return None;
    }

    let expected_text = match &assertion.expectation {
        Expectation::Value(value) => {
            format!("Value: {}", value)
        }

        Expectation::Error(error) => {
            format!("Error containing: {}", error)
        }

        Expectation::ExactError(error) => {
            format!("Exact error: {}", error)
        }
    };

    let actual_text = match actual {
        Ok(value) => format!("Value: {}", value),
        Err(error) => format!("Error: {}", error),
    };

    Some(AssertionFailure {
        test_name: test_name.to_string(),
        assertion_number,
        line_number: assertion.line_number,
        expression: assertion.expression.clone(),
        expected: expected_text,
        actual: actual_text,
    })
}

pub fn first_difference(expected: &str, actual: &str) -> Option<usize> {
    let mut expected_chars = expected.chars();
    let mut actual_chars = actual.chars();

    let mut position = 1;

    loop {
        match (expected_chars.next(), actual_chars.next()) {
            (None, None) => return None,

            (Some(a), Some(b)) if a == b => {
                position += 1;
            }

            _ => return Some(position),
        }
    }
}

pub fn visible_whitespace(input: &str) -> String {
    let mut output = String::new();

    for character in input.chars() {
        match character {
            ' ' => output.push('·'),
            '\t' => output.push_str("\\t"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\\' => output.push_str("\\\\"),
            _ => output.push(character),
        }
    }

    output
}

pub fn format_failure(suite_name: &str, failure: &AssertionFailure) -> String {
    let mut report = String::new();

    report.push_str(&format!(
        "\n  Failure: {} #{}\n",
        failure.test_name, failure.assertion_number,
    ));

    report.push_str(&format!(
        "  Source: tests/suites/{}.test:{}\n",
        suite_name, failure.line_number,
    ));

    report.push_str("  Expression:\n");

    for line in failure.expression.lines() {
        report.push_str(&format!("    {}\n", line));
    }

    report.push_str(&format!("  Expected: {}\n", failure.expected,));

    report.push_str(&format!("  Actual:   {}\n", failure.actual,));

    // Compare the contents of two returned values.
    if let (Some(expected), Some(actual)) = (
        failure.expected.strip_prefix("Value: "),
        failure.actual.strip_prefix("Value: "),
    ) {
        if let Some(position) = first_difference(expected, actual) {
            report.push_str(&format!("  First difference: character {}\n", position,));
        }

        report.push_str(&format!(
            "  Expected length: {} characters\n",
            expected.chars().count(),
        ));

        report.push_str(&format!(
            "  Actual length:   {} characters\n",
            actual.chars().count(),
        ));

        report.push_str(&format!(
            "  Visible expected: {}\n",
            visible_whitespace(expected),
        ));

        report.push_str(&format!(
            "  Visible actual:   {}\n",
            visible_whitespace(actual),
        ));
    }

    report.push('\n');

    report
}

pub fn format_report(result: &SuiteResult) -> String {
    let mut report = String::new();

    let separator = "=".repeat(60);

    report.push_str(&format!("\n{}\n", separator));

    report.push_str(&format!("TEST SUITE: {}\n", result.name));

    report.push_str(&format!("{}\n", separator));

    for case in &result.cases {
        let status = if case.passed() { "PASS" } else { "FAIL" };

        report.push_str(&format!(
            "[{}] {} ({}/{} assertions, {:.3} ms)\n",
            status,
            case.name,
            case.passed_assertions,
            case.total_assertions,
            case.duration.as_secs_f64() * 1000.0,
        ));

        if case.skipped_assertions > 0 {
            report.push_str(&format!(
                "  Skipped assertions: {}\n",
                case.skipped_assertions,
            ));
        }

        for failure in &case.failures {
            report.push_str(&format_failure(&result.name, failure));
        }
    }

    report.push_str(&format!("{}\n", separator));

    report.push_str("SUMMARY\n");

    report.push_str(&format!("  Total cases:        {}\n", result.total_cases(),));

    report.push_str(&format!(
        "  Passed cases:       {}\n",
        result.passed_cases(),
    ));

    report.push_str(&format!(
        "  Failed cases:       {}\n",
        result.failed_cases(),
    ));

    report.push_str(&format!(
        "  Total assertions:   {}\n",
        result.total_assertions(),
    ));

    report.push_str(&format!(
        "  Passed assertions:  {}\n",
        result.passed_assertions(),
    ));

    report.push_str(&format!(
        "  Failed assertions:  {}\n",
        result.failed_assertions(),
    ));

    report.push_str(&format!(
        "  Skipped assertions: {}\n",
        result.skipped_assertions(),
    ));

    report.push_str(&format!(
        "  Case pass rate:     {:.2}%\n",
        result.case_pass_rate(),
    ));

    report.push_str(&format!(
        "  Assertion pass rate:{:>7.2}%\n",
        result.assertion_pass_rate(),
    ));

    report.push_str(&format!(
        "  Execution time:     {:.3} ms\n",
        result.duration.as_secs_f64() * 1000.0,
    ));

    let status = if result.passed() { "PASSED" } else { "FAILED" };

    report.push_str(&format!("\nRESULT: {}\n", status,));

    report.push_str(&format!("{}\n", separator,));

    report
}

#[derive(Debug)]
pub struct TimingEntry {
    pub suite_name: String,
    pub case_name: String,
    pub duration: Duration,
    pub assertion_count: usize,
}

pub fn slowest_cases(results: &[SuiteResult], limit: usize) -> Vec<TimingEntry> {
    let mut entries = Vec::new();

    for suite in results {
        for case in &suite.cases {
            entries.push(TimingEntry {
                suite_name: suite.name.clone(),
                case_name: case.name.clone(),
                duration: case.duration,
                assertion_count: case.total_assertions,
            });
        }
    }

    entries.sort_by(|a, b| b.duration.cmp(&a.duration));

    entries.truncate(limit);

    entries
}

pub fn format_timing_report(results: &[SuiteResult], limit: usize) -> String {
    let entries = slowest_cases(results, limit);

    let mut report = String::new();

    report.push_str("\nSLOWEST TEST CASES\n");
    report.push_str(&format!("{}\n", "=".repeat(60)));

    for (index, entry) in entries.iter().enumerate() {
        report.push_str(&format!(
            "{:>3}. {:>10.3} ms  {}::{} ({} assertions)\n",
            index + 1,
            entry.duration.as_secs_f64() * 1000.0,
            entry.suite_name,
            entry.case_name,
            entry.assertion_count,
        ));
    }

    report
}
