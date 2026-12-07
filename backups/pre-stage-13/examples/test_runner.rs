#[allow(dead_code)]
#[path = "../tests/common/mod.rs"]
mod common;

use common::test_parser::parse_test_suite;

use common::test_runner::{
    format_failure, format_report, format_timing_report, run_filtered_suite,
};

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

#[derive(Debug, Default)]
struct Options {
    suite: Option<String>,
    filter: Option<String>,
    slowest: Option<usize>,
    list: bool,
    quiet: bool,
    help: bool,
}

fn parse_options(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut options = Options::default();
    let mut args = args.into_iter();

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--suite" => {
                options.suite = Some(args.next().ok_or("--suite requires a name")?);
            }

            "--filter" => {
                options.filter = Some(args.next().ok_or("--filter requires a pattern")?);
            }

            "--slowest" => {
                let value = args.next().ok_or("--slowest requires a number")?;

                options.slowest = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| "Invalid slowest count".to_string())?,
                );
            }

            "--list" => options.list = true,

            "--quiet" => options.quiet = true,

            "--help" | "-h" => {
                options.help = true;
            }

            _ => {
                return Err(format!("Unknown argument: {}", argument));
            }
        }
    }

    Ok(options)
}

fn print_help() {
    println!(
        "\
S-EXPRESSION TEST RUNNER

USAGE:
    cargo run --example test_runner -- [OPTIONS]

OPTIONS:
    --suite NAME       Select a suite
    --filter PATTERN   Filter named test cases
    --slowest N        Display N slowest cases
    --list             List available test cases
    --quiet            Display summaries and failures
    --help, -h         Display this help message

EXAMPLES:
    cargo run --example test_runner
    cargo run --example test_runner -- --suite macros
    cargo run --example test_runner -- --filter closure
    cargo run --example test_runner -- --slowest 10
    cargo run --example test_runner -- --list
"
    );
}

fn discover_suites() -> Result<Vec<PathBuf>, String> {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("suites");

    let mut suites = Vec::new();

    let entries = fs::read_dir(&directory).map_err(|error| error.to_string())?;

    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;

        let path = entry.path();

        if path.is_file() && path.extension().and_then(|value| value.to_str()) == Some("test") {
            suites.push(path);
        }
    }

    suites.sort();

    Ok(suites)
}

fn run(options: Options) -> Result<bool, String> {
    if options.help {
        print_help();
        return Ok(true);
    }

    let start = Instant::now();

    let paths = discover_suites()?;

    let mut results = Vec::new();
    let mut matched_suites = 0;
    let mut matched_cases = 0;

    for path in paths {
        let name = path
            .file_stem()
            .and_then(|value| value.to_str())
            .ok_or("Invalid suite filename")?
            .to_string();

        if let Some(selected) = &options.suite {
            if &name != selected {
                continue;
            }
        }

        matched_suites += 1;

        let contents =
            fs::read_to_string(&path).map_err(|error| format!("{}: {}", path.display(), error))?;

        let suite = parse_test_suite(&name, &contents)
            .map_err(|error| format!("{}: {}", path.display(), error))?;

        if options.list {
            for case in &suite.cases {
                if let Some(pattern) = &options.filter {
                    if !case.name.to_lowercase().contains(&pattern.to_lowercase()) {
                        continue;
                    }
                }

                println!("{}::{}", name, case.name);

                matched_cases += 1;
            }

            continue;
        }

        let result = run_filtered_suite(&suite, options.filter.as_deref());

        if result.total_cases() == 0 {
            continue;
        }

        matched_cases += result.total_cases();

        if options.quiet {
            let status = if result.passed() { "PASS" } else { "FAIL" };

            println!(
                "[{}] {} ({}/{} assertions)",
                status,
                result.name,
                result.passed_assertions(),
                result.total_assertions(),
            );

            for case in &result.cases {
                for failure in &case.failures {
                    print!("{}", format_failure(&result.name, failure,));
                }
            }
        } else {
            print!("{}", format_report(&result));
        }

        results.push(result);
    }

    if matched_suites == 0 {
        return Err("No matching suites found".to_string());
    }

    if matched_cases == 0 {
        return Err("No matching test cases found".to_string());
    }

    if options.list {
        println!("\n{} test cases found", matched_cases);
        return Ok(true);
    }

    if let Some(limit) = options.slowest {
        print!("{}", format_timing_report(&results, limit));
    }

    let total_cases: usize = results.iter().map(|result| result.total_cases()).sum();

    let passed_cases: usize = results.iter().map(|result| result.passed_cases()).sum();

    let total_assertions: usize = results.iter().map(|result| result.total_assertions()).sum();

    let passed_assertions: usize = results
        .iter()
        .map(|result| result.passed_assertions())
        .sum();

    let failed_assertions: usize = results
        .iter()
        .map(|result| result.failed_assertions())
        .sum();

    let skipped_assertions: usize = results
        .iter()
        .map(|result| result.skipped_assertions())
        .sum();

    let passed = results.iter().all(|result| result.passed());

    println!("\n{}", "=".repeat(60));
    println!("GLOBAL TEST SUMMARY");
    println!("{}", "=".repeat(60));

    println!("Suites executed:   {}", results.len());

    println!("Cases passed:      {}/{}", passed_cases, total_cases);

    println!(
        "Assertions passed: {}/{}",
        passed_assertions, total_assertions
    );

    println!("Failed assertions: {}", failed_assertions);
    println!("Skipped assertions: {}", skipped_assertions);

    println!(
        "Total time:        {:.3} ms",
        start.elapsed().as_secs_f64() * 1000.0
    );

    println!("RESULT: {}", if passed { "PASSED" } else { "FAILED" });

    Ok(passed)
}

fn main() -> ExitCode {
    let options = match parse_options(env::args().skip(1)) {
        Ok(options) => options,

        Err(error) => {
            eprintln!("Error: {}", error);
            return ExitCode::from(2);
        }
    };

    match run(options) {
        Ok(true) => ExitCode::SUCCESS,

        Ok(false) => ExitCode::FAILURE,

        Err(error) => {
            eprintln!("Error: {}", error);
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn default_options() {
        let options = parse_options(arguments(&[])).unwrap();

        assert!(options.suite.is_none());
        assert!(options.filter.is_none());
        assert!(!options.list);
        assert!(!options.quiet);
    }

    #[test]
    fn suite_option() {
        let options = parse_options(arguments(&["--suite", "macros"])).unwrap();

        assert_eq!(options.suite.as_deref(), Some("macros"));
    }

    #[test]
    fn filter_option() {
        let options = parse_options(arguments(&["--filter", "closure"])).unwrap();

        assert_eq!(options.filter.as_deref(), Some("closure"));
    }

    #[test]
    fn slowest_option() {
        let options = parse_options(arguments(&["--slowest", "10"])).unwrap();

        assert_eq!(options.slowest, Some(10));
    }

    #[test]
    fn combined_options() {
        let options = parse_options(arguments(&[
            "--suite",
            "macros",
            "--filter",
            "increment",
            "--slowest",
            "5",
            "--quiet",
        ]))
        .unwrap();

        assert_eq!(options.suite.as_deref(), Some("macros"));

        assert_eq!(options.filter.as_deref(), Some("increment"));

        assert_eq!(options.slowest, Some(5));
        assert!(options.quiet);
    }

    #[test]
    fn list_option() {
        let options = parse_options(arguments(&["--list"])).unwrap();

        assert!(options.list);
    }

    #[test]
    fn help_option() {
        let options = parse_options(arguments(&["--help"])).unwrap();

        assert!(options.help);
    }

    #[test]
    fn unknown_option() {
        assert!(parse_options(arguments(&["--unknown"])).is_err());
    }

    #[test]
    fn missing_suite_name() {
        assert!(parse_options(arguments(&["--suite"])).is_err());
    }

    #[test]
    fn invalid_slowest_count() {
        assert!(parse_options(arguments(&["--slowest", "abc"])).is_err());
    }
}
