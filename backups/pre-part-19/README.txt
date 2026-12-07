Lisp S-Expression Interpreter

A small Lisp dialect implemented in Rust. The interpreter tokenizes, parses, evaluates, and prints symbolic expressions (S-expressions). It supports global and local environments, dynamic and lexical scoping, higher-order functions, macros, file loading, and an interactive REPL.

Status: Parts 1–18 complete; 929/929 automated tests passing, as reported at the end of development.

Getting started

Install Rust and Cargo, then open a terminal in the sexpression project directory.

    cargo build

No separate Lisp runtime is needed.

Running the interpreter

Interactive mode:

    cargo run -- repl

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

Automated test mode:

    cargo run
    cat results.txt

The program reads test.txt and expected.txt, compares printed results, and writes pass/fail information to results.txt. Each line in test.txt must have exactly one corresponding expected output on the same line in expected.txt. Tests share a global environment, so order matters. Keep the supplied Lisp library files in the working directory.

    wc -l test.txt expected.txt

Expected final summary: 929/929 tests passed.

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
    enum SExpression {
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

Project structure

    sexpression/
        Cargo.toml
        Cargo.lock
        src/
            main.rs
        test.txt
        expected.txt
        results.txt
        functional.lisp
        macros.lisp
        integration.lisp
        README.txt

Development status

    Parts 1–8   Core parser, evaluator, environments and functions
    Part 9      Comments
    Part 10     List function
    Part 11     Print function
    Part 12     Multiline REPL
    Part 13     File loading
    Part 14     Strings                  303 tests
    Part 15     Let expressions          365 tests
    Part 16     Lambda functions         493 tests
    Part 17     Higher-order functions   630 tests
    Part 18     Macros                   929 tests

Known limitations

-   This is a custom Lisp dialect, not a full Common Lisp or Scheme implementation.
-   Ordinary functions do not yet strictly validate argument counts. Macro parameter validation occurs at invocation; duplicate parameter names are not rejected.
-   Macros are non-hygienic and dynamically scoped during expansion. Fixed temporary names in swap can collide with caller bindings.
-   set, incf, decf, and swap modify global bindings, not local variables.
-   Built-in functions and macros cannot be passed directly as higher-order callbacks. Invalid callbacks on empty lists may go undetected.
-   macroexpand expands only a named outermost macro once and may differ from normal evaluation when a macro name conflicts with a built-in operator.
-   Deep recursion or large lists may exhaust the Rust call stack. Tail-call optimization and macro expansion limits are not implemented.
-   The REPL supports multiline parenthesized expressions, not unfinished strings or general multiple-expression input on one line.
-   The test harness treats parsing and evaluation errors as failures; expected-error cases must be checked manually. Test inputs must be one expression per line.
-   Global definitions are not saved automatically between sessions.

Possible future work

Strict function argument validation, variadic parameters, quasiquote and unquote, first-class built-in functions, hygienic macros, improved diagnostics, and tail-call optimization.

Documentation updated for the completion of Part 18. The final test count reflects the reported project results; this README was prepared from the earlier README and development history, not a fresh build of the final Rust source.
