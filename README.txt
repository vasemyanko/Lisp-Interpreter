Lisp S-Expression Interpreter

A small Lisp dialect implemented in Rust. The interpreter tokenizes, parses, evaluates, and prints symbolic expressions (S-expressions). It supports global and local environments, dynamic and lexical scoping, higher-order functions, macros, file loading, and an interactive REPL.

Status: The interpreter supports 17 structured test suites, including 929 migrated regression assertions. The expected native Rust test count is 160.

Project justification

The purpose of this project is to demonstrate how a programming language can be implemented from first principles, from reading source text to evaluating expressions and producing results. Lisp was selected because its uniform S-expression syntax provides a compact foundation for exploring recursion, symbolic computation, evaluation rules, and the relationship between code and data.

Rust provides a useful implementation language because its enums, pattern matching, ownership model, and boxed recursive types make the representation and manipulation of language structures explicit. Implementing the interpreter directly, rather than relying on an existing Lisp runtime, makes tokenization, parsing, environment lookup, function application, and macro expansion observable and understandable.

The project extends beyond basic arithmetic and list processing to demonstrate dynamic and lexical scoping, closures, higher-order functions, and macros. These features connect programming language theory with practical implementation decisions. The interactive REPL and loadable Lisp libraries provide a way to experiment with the language and combine its features in larger programs.

The testing architecture is justified by the need to verify both individual operations and interactions between language features. Native Rust tests and readable Lisp test suites provide complementary coverage, while isolated environments, expected-error checks, and printed-output assertions make failures easier to reproduce and diagnose. Preserving the original 929 regression assertions helps ensure that improvements to the implementation do not invalidate previously supported behavior. The final testing configuration uses Rust and Cargo without additional testing libraries, keeping the project straightforward to build, inspect, and distribute.

The goal is an educational, extensible interpreter with documented behavior and limitations, rather than a complete implementation of an existing Lisp standard.

Getting started

Install Rust and Cargo, then open a terminal in the sexpression project directory.

    cargo build

Running the interpreter

Interactive mode:

    cargo run

The command cargo run -- repl also opens the REPL.

Example session:

    Lisp> (add 3 5)
    8
    Lisp> (set a 10)
    10
    Lisp> (def square (x) (mul x x))
    (function (x) (mul x x))
    Lisp> (square 6)
    36
    Lisp> exit

Parenthesized expressions may span multiple lines. The continuation prompt appears until parentheses are balanced. Definitions persist within a session. Type exit to quit.

Automated testing:

    cargo test --all-targets

For readable suite reports, run:

    cargo run --example test_runner -- --quiet

Testing is separate from normal interpreter execution. Run commands from the project root so that relative Lisp library paths resolve correctly. See Testing infrastructure below for details.

Supported operations

    Category           Operations
    -----------------  ----------------------------------------------
    Lists              car, cdr, cons, list
    Evaluation         quote, ', eval
    Variables          set, let, let*
    Predicates         nil?, atom?, list?, string?, eq?, equal?
    Logic              and?, or?
    Conditionals       if, cond
    Arithmetic         add, sub, mul, div, rem
    Comparison         lt
    Functions          function, def, lambda
    Higher-order       map, filter, reduce
    Strings            concat, length, substring
    Input/output       print, load
    Macros             macro, defmacro, macroexpand

Syntax and data

Atoms represent symbols and numeric values. Pairs contain two S-expressions; proper lists end in the empty list (). Strings are enclosed in double quotes. Closures contain parameters, a body, and a captured local environment.

The empty list () is false; all other values are true. Predicates return T or (). Unknown symbols evaluate to themselves. A single quote abbreviates quote. Semicolons begin comments outside strings and continue to the end of the line.

    (quote (a b c))          => (a b c)
    '(a b c)                 => (a b c)
    (car '(a b c))           => a
    (cdr '(a b c))           => (b c)
    (cons 'a '(b c))         => (a b c)
    (list 1 (add 2 3) "hi")  => (1 5 "hi")
    (eq? 'a 'a)              => T
    (equal? '(a b) '(a b))   => T

The => notation in this README indicates expected output, not Lisp syntax. eq? compares atoms or strings; equal? performs structural comparison.

Arithmetic and conditionals

    (add 4 5)                => 9
    (sub 10 3)               => 7
    (mul 4 5)                => 20
    (div 20 4)               => 5
    (rem 10 3)               => 1
    (lt 3 5)                 => T
    (if (lt 3 5) 10 20)      => 10

Strings

    (string? "hello")          => T
    (concat "Hello" " World")  => "Hello World"
    (length "hello")           => 5
    (substring "hello" 1 4)    => "ell"

Substring indices are zero-based, with an inclusive start and exclusive end. Length and substring operate on Unicode scalar values rather than bytes. Strings support escaped quotes, backslashes, newlines, tabs, and carriage returns.

Variables and local environments

    (set n 10)                           => 10
    (let ((n 20)) (add n 1))              => 21
    n                                    => 10
    (let* ((x 2) (y (add x 3))) (mul x y)) => 10

set creates or replaces global bindings. let evaluates binding expressions before installing the new local environment. let* installs bindings sequentially, so later bindings can refer to earlier ones. Both evaluate a single body expression.

Functions and closures

    (set square (function (x) (mul x x)))
    (square 5)                          => 25
    (def add-two (a b) (add a b))
    (add-two 7 8)                       => 15
    ((lambda (x) (mul x x)) 6)           => 36

function and def use dynamic scoping. lambda captures the local environment at creation time and uses lexical scoping. Global bindings remain accessible through the live global environment.

    (def make-adder (n) (lambda (x) (add x n)))
    (set add-five (make-adder 5))
    (add-five 10)                       => 15

Closures print in function notation without exposing their captured environment.

Higher-order functions

map transforms each element; filter retains elements whose predicate returns a nonempty value; reduce accumulates a result from left to right.

    (map (lambda (x) (mul x x)) '(1 2 3))
    => (1 4 9)

    (filter (lambda (x) (lt x 4)) '(1 2 3 4 5))
    => (1 2 3)

    (reduce (lambda (a b) (add a b)) 0 '(1 2 3 4 5))
    => 15

    (reduce (lambda (a b) (cons b a)) () '(a b c))
    => (c b a)

Callbacks receive already evaluated list elements. Named user-defined functions and closures are supported. reduce requires an initial accumulator and returns it unchanged for an empty list.

Macros

Macros receive unevaluated arguments, evaluate their macro body to construct an expansion, and evaluate that expansion in the caller’s environment. defmacro defines a named macro; macro constructs its list representation.

    (defmacro increment (x) (list 'add x 1))
    (increment (mul 2 3))
    => 7

Inspect an expansion without executing the generated expression:

    (macroexpand '(increment (mul 2 3)))
    => (add (mul 2 3) 1)

    (eval (macroexpand '(increment 10)))
    => 11

macroexpand performs one outermost named macro expansion. The macro body itself can have side effects. Macro calls validate argument counts and require symbol parameters.

Libraries and file loading

load reads and evaluates expressions from a file in sequence and returns the last result (or () for an empty file). Relative paths are resolved from the working directory. print displays a value and returns that value; the REPL may therefore display it twice.

    (load "functional.lisp")            => 56
    (fp-squares '(2 3 4))               => (4 9 16)
    (fp-sum-even-squares '(1 2 3 4 5 6)) => 56

    (load "macros.lisp")                => T
    (set counter 0)                     => 0
    (incf counter)                      => 1
    (when T (incf counter))             => 2
    (unless () (incf counter))          => 3
    (begin (incf counter) (incf counter)) => 5
    (decf counter)                      => 4

The macro library provides when, unless, if-not, incf, decf, begin (two expressions), and swap (two global variables). The functional library provides fp-square, fp-even, fp-sum, fp-squares, fp-evens, and fp-sum-even-squares.

    (load "integration.lisp")          => 36
    integration-counter                => 1

The integration program loads both libraries and combines closures, filtering, mapping, reduction, macros, and global state.

Implementation

The recursive Rust representation is:

    #[derive(Debug, PartialEq, Clone)]
    pub enum SExpression {
        Atom(String),
        String(String),
        Pair(Box<SExpression>, Box<SExpression>),
        Empty,
        Closure {
            parameters: Box<SExpression>,
            body: Box<SExpression>,
            environment: Box<SExpression>,
        },
    }

Processing stages: tokenize -> parse_expression -> eval -> print_expression.

Global bindings use a vector of name/value pairs. Lookup searches the local stack before the global environment. Built-in operators take precedence over user-defined bindings in ordinary evaluation. Named functions push a temporary local frame; closures install their captured local environment and restore the caller’s environment afterward. Macro expansion binds raw arguments and restores the caller’s stack before evaluating the expansion. apply_function_values handles already evaluated arguments for higher-order functions.

Testing infrastructure

The final project includes the following ten testing methods and supporting capabilities:

1. Native Rust testing
   Rust's built-in test framework verifies interpreter behavior, the test format parser, suite execution, and command-line option handling.

2. Structured test file format
   Plain-text .test files describe named test cases, Lisp expressions, and expected results without requiring additional Rust code.

3. Custom test suite runner
   The runner parses suites, evaluates expressions, compares expectations, and reports assertion and case totals. Ordinary assertion failures do not prevent subsequent assertions from running.

4. Expected-error testing
   Tests can require an error containing a specified substring or an exact error message. Matching is case-sensitive.

5. Environment isolation and setup
   Each named case receives a fresh interpreter environment. Assertions within a case share that environment. Optional suite setup runs before every selected case. If setup fails, the remaining setup and case assertions are skipped. External file side effects are not isolated.

6. Migrated legacy regression tests
   tests/suites/legacy.test preserves all 929 original assertions in their original order within one named case, retaining their shared environment.

7. Feature-specific test suites
   Seventeen suite files organize coverage by language feature, including integration, setup, output, and legacy regression coverage.

8. Detailed failure reporting
   Reports identify the failing case, assertion number, source line, expression, expected result, and actual result. Value mismatches can include the first differing character and visible whitespace. Summaries include passed, failed, and skipped assertions.

9. Command-line testing
   The dedicated example executable discovers .test files and supports suite selection, case filtering, listing, concise reports, and help.

10. Printed-output testing
    Tests can verify the ordered output of Lisp print operations separately from the returned value, including output produced before an error. Capture records interpreter print operations rather than arbitrary operating-system standard output.

Test file format

    Directive       Meaning
    --------------  -----------------------------------------------
    [setup]         Optional setup section before named cases
    [test NAME]     Start a named test case
    => VALUE        Expected printed representation of return value
    !> MESSAGE      Expected error containing MESSAGE
    !=> MESSAGE     Expected exact error message
    >> VALUE        Expected printed output line (repeat in order)
    >>!             Require no printed output
    ; comment       Comment-only line

Example suite:

    [setup]
    (set base 10)
    => 10

    [test arithmetic]
    (add base 5)
    => 15
    >>!

    [test multiline expression]
    (add
        (mul 2 3)
        base)
    => 16

    [test division by zero]
    (div base 0)
    !=> Division by zero

    [test printed output]
    (list (print base) (print 20))
    => (10 20)
    >> 10
    >> 20

Every expression must have a value or error expectation. Output directives follow that expectation. Omitting output directives means output is not checked. Blank lines and comment-only lines are permitted. Each case must have a unique name and at least one assertion. A setup section, if present, must precede all cases.

Testing commands

    cargo test --all-targets
        Run all native tests, including command-line runner tests.

    cargo test --test interpreter_tests
        Run direct interpreter tests.

    cargo test --test parser_tests
        Test the structured test file parser.

    cargo test --test suite_tests
        Run registered suites and runner tests.

    cargo test --example test_runner
        Test command-line option handling.

    cargo test suite_legacy -- --nocapture
        Run the 929 migrated legacy assertions and display the report.

    cargo run --example test_runner
        Discover and execute all external suites with detailed reports.

    cargo run --example test_runner -- --quiet
        Execute all external suites with concise reports.

    cargo run --example test_runner -- --suite macros
        Execute the macros suite.

    cargo run --example test_runner -- --filter closure
        Select named cases containing the pattern (case-insensitive).

    cargo run --example test_runner -- --list
        List available suite and case names.

    cargo run --example test_runner -- --help
        Display supported options.

Suite selection and case filtering can be combined. The command-line runner returns exit status 0 for success, 1 for assertion failures, and 2 for command or runner errors.

Expected final testing inventory

    Direct interpreter tests       41
    Test format parser tests       40
    Runner and suite tests         71
    Command-line tests              8
    Total native Rust tests       160
    External suite files           17
    Migrated legacy assertions    929

The legacy assertions are executed within the suite tests and are not additional native Rust test functions. Use the commands above to verify the expected test counts.

Project structure

    sexpression/
        Cargo.toml
        Cargo.lock
        README.txt
        functional.lisp
        macros.lisp
        integration.lisp
        src/
            lib.rs
            main.rs
        examples/
            test_runner.rs
        tests/
            interpreter_tests.rs
            parser_tests.rs
            suite_tests.rs
            common/
                mod.rs
                test_parser.rs
                test_runner.rs
            suites/
                arithmetic.test
                closures.test
                control_flow.test
                errors.test
                functions.test
                higher_order.test
                integration.test
                legacy.test
                lists.test
                macros.test
                output.test
                parser.test
                predicates.test
                scoping.test
                setup.test
                strings.test
                variables.test

src/lib.rs contains the interpreter implementation and output capture support. src/main.rs provides the interactive REPL. The tests/common directory contains shared testing infrastructure. The examples directory contains the standalone command-line test runner. Additional Lisp fixtures referenced by tests must remain in the project.

Known limitations

-   This is a custom Lisp dialect, not a full Common Lisp or Scheme implementation.
-   Ordinary functions do not yet strictly validate argument counts. Macro parameter validation occurs at invocation; duplicate parameter names are not rejected.
-   Macros are non-hygienic and dynamically scoped during expansion. Fixed temporary names in swap can collide with caller bindings.
-   set, incf, decf, and swap modify global bindings, not local variables.
-   Built-in functions and macros cannot be passed directly as higher-order callbacks. Invalid callbacks on empty lists may go undetected.
-   macroexpand expands only a named outermost macro once and may differ from normal evaluation when a macro name conflicts with a built-in operator.
-   Deep recursion or large lists may exhaust the Rust call stack. Tail-call optimization and macro expansion limits are not implemented.
-   The REPL supports multiline parenthesized expressions, not unfinished strings or general multiple-expression input on one line.
-   Structured tests compare textual return representations and captured Lisp print output. Output directives trim surrounding whitespace; capture is thread-local and is not designed for nested capture or panic recovery.
-   Global definitions are not saved automatically between sessions.

Possible future work

Strict function argument validation, variadic parameters, quasiquote and unquote, first-class built-in functions, hygienic macros, improved diagnostics, and tail-call optimization.