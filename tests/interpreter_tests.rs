mod common;

use common::TestSession;

#[test]
fn arithmetic_addition() {
    let mut session = TestSession::new();
    session.expect("(add 2 3)", "5");
}

#[test]
fn arithmetic_subtraction() {
    let mut session = TestSession::new();
    session.expect("(sub 10 3)", "7");
}

#[test]
fn arithmetic_multiplication() {
    let mut session = TestSession::new();
    session.expect("(mul 4 5)", "20");
}

#[test]
fn arithmetic_division() {
    let mut session = TestSession::new();
    session.expect("(div 20 4)", "5");
}

#[test]
fn arithmetic_remainder() {
    let mut session = TestSession::new();
    session.expect("(rem 10 3)", "1");
}

#[test]
fn arithmetic_nested() {
    let mut session = TestSession::new();
    session.expect("(add (mul 2 3) (sub 10 4))", "12");
}

#[test]
fn list_creation() {
    let mut session = TestSession::new();
    session.expect("(list 1 2 3)", "(1 2 3)");
}

#[test]
fn list_car() {
    let mut session = TestSession::new();
    session.expect("(car '(a b c))", "a");
}

#[test]
fn list_cdr() {
    let mut session = TestSession::new();
    session.expect("(cdr '(a b c))", "(b c)");
}

#[test]
fn list_cons() {
    let mut session = TestSession::new();
    session.expect("(cons 1 '(2 3))", "(1 2 3)");
}

#[test]
fn list_empty() {
    let mut session = TestSession::new();
    session.expect("(list)", "()");
}

#[test]
fn string_literal() {
    let mut session = TestSession::new();
    session.expect("\"hello\"", "\"hello\"");
}

#[test]
fn string_concatenation() {
    let mut session = TestSession::new();
    session.expect("(concat \"hello\" \" world\")", "\"hello world\"");
}

#[test]
fn string_length() {
    let mut session = TestSession::new();
    session.expect("(length \"hello\")", "5");
}

#[test]
fn string_substring() {
    let mut session = TestSession::new();
    session.expect("(substring \"hello\" 1 4)", "\"ell\"");
}

#[test]
fn environment_assignment() {
    let mut session = TestSession::new();

    session.expect("(set x 10)", "10");
    session.expect("x", "10");
}

#[test]
fn environment_reassignment() {
    let mut session = TestSession::new();

    session.expect("(set x 10)", "10");
    session.expect("(set x 20)", "20");
    session.expect("x", "20");
}

#[test]
fn environment_isolation() {
    let mut first = TestSession::new();
    let mut second = TestSession::new();

    first.expect("(set x 100)", "100");
    second.expect("(set x 200)", "200");

    first.expect("x", "100");
    second.expect("x", "200");
}

#[test]
fn environment_local_scope() {
    let mut session = TestSession::new();

    session.expect("(set x 100)", "100");
    session.expect("(let ((x 20)) x)", "20");
    session.expect("x", "100");
}

#[test]
fn environment_sequential_bindings() {
    let mut session = TestSession::new();

    session.expect("(let* ((x 10) (y (add x 5))) y)", "15");
}

#[test]
fn error_division_by_zero() {
    let mut session = TestSession::new();
    session.expect_error("(div 10 0)");
}

#[test]
fn error_missing_parenthesis() {
    let mut session = TestSession::new();
    session.expect_error("(add 2 3");
}

#[test]
fn error_unterminated_string() {
    let mut session = TestSession::new();
    session.expect_error("\"hello");
}

#[test]
fn error_trailing_tokens() {
    let mut session = TestSession::new();
    session.expect_error("(add 2 3) (add 4 5)");
}

#[test]
fn error_macro_too_few_arguments() {
    let mut session = TestSession::new();

    session.expect("(defmacro identity (x) x)", "(macro (x) x)");

    session.expect_error("(identity)");
}

#[test]
fn error_macro_too_many_arguments() {
    let mut session = TestSession::new();

    session.expect("(defmacro identity (x) x)", "(macro (x) x)");

    session.expect_error("(identity 10 20)");
}

#[test]
fn error_environment_cleanup() {
    let mut session = TestSession::new();

    session.expect("(set x 100)", "100");

    session.expect("(defmacro broken (x) (div 1 0))", "(macro (x) (div 1 0))");

    session.expect_error("(broken 5)");
    session.expect("x", "100");
}

#[test]
fn closure_capture() {
    let mut session = TestSession::new();

    session.expect(
        "(def make-adder (n) (lambda (x) (add x n)))",
        "(function (n) (lambda (x) (add x n)))",
    );

    session.expect("(set add-five (make-adder 5))", "(function (x) (add x n))");

    session.expect("(add-five 10)", "15");
    session.expect("(add-five 20)", "25");
}

#[test]
fn higher_order_map() {
    let mut session = TestSession::new();

    session.expect("(map (lambda (x) (mul x x)) '(1 2 3))", "(1 4 9)");
}

#[test]
fn higher_order_filter() {
    let mut session = TestSession::new();

    session.expect("(filter (lambda (x) (lt x 3)) '(1 2 3 4))", "(1 2)");
}

#[test]
fn higher_order_reduce() {
    let mut session = TestSession::new();

    session.expect("(reduce (lambda (a b) (add a b)) 0 '(1 2 3))", "6");
}

#[test]
fn macro_expansion() {
    let mut session = TestSession::new();

    session.expect(
        "(defmacro inc (x) (list 'add x 1))",
        "(macro (x) (list (quote add) x 1))",
    );

    session.expect("(macroexpand '(inc 10))", "(add 10 1)");

    session.expect("(inc 10)", "11");
}

#[test]
fn macro_unevaluated_arguments() {
    let mut session = TestSession::new();

    session.expect("(defmacro ignore (x) 42)", "(macro (x) 42)");

    session.expect("(ignore (div 1 0))", "42");
}

#[test]
fn output_single_print() {
    let mut session = TestSession::new();

    let result = session.evaluate_with_output("(print 42)");

    assert_eq!(result.value.unwrap(), "42");
    assert_eq!(result.output, vec!["42"]);
}

#[test]
fn output_no_print() {
    let mut session = TestSession::new();

    let result = session.evaluate_with_output("(add 2 3)");

    assert_eq!(result.value.unwrap(), "5");
    assert!(result.output.is_empty());
}

#[test]
fn output_multiple_prints() {
    let mut session = TestSession::new();

    let result = session.evaluate_with_output("(list (print 1) (print 2) (print 3))");

    assert_eq!(result.value.unwrap(), "(1 2 3)");

    assert_eq!(result.output, vec!["1", "2", "3"]);
}

#[test]
fn output_nested_print() {
    let mut session = TestSession::new();

    let result = session.evaluate_with_output("(print (print 10))");

    assert_eq!(result.value.unwrap(), "10");
    assert_eq!(result.output, vec!["10", "10"]);
}

#[test]
fn output_before_error() {
    let mut session = TestSession::new();

    let result = session.evaluate_with_output("(list (print 10) (div 1 0))");

    assert!(result.value.is_err());
    assert_eq!(result.output, vec!["10"]);
}

#[test]
fn output_resets_between_evaluations() {
    let mut session = TestSession::new();

    let first = session.evaluate_with_output("(print 10)");

    let second = session.evaluate_with_output("(print 20)");

    assert_eq!(first.output, vec!["10"]);
    assert_eq!(second.output, vec!["20"]);
}

#[test]
fn output_string_representation() {
    let mut session = TestSession::new();

    let result = session.evaluate_with_output("(print \"hello\")");

    assert_eq!(result.output, vec!["\"hello\""]);
}

#[test]
fn output_conditional_branch() {
    let mut session = TestSession::new();

    let result = session.evaluate_with_output("(if T (print 10) (print 20))");

    assert_eq!(result.value.unwrap(), "10");
    assert_eq!(result.output, vec!["10"]);
}
