; Final interpreter integration program

(load "functional.lisp")
(load "macros.lisp")

; Global state

(set integration-counter 0)

; Higher-order functions and closures

(def make-transformer (n)
    (lambda (x)
        (mul x n)))

(set triple (make-transformer 3))

; Functional programming pipeline

(def process-numbers (items)
    (reduce
        (lambda (a b) (add a b))
        0
        (map triple
            (filter fp-even items))))

; Macro-based conditional execution

(def run-process (items)
    (begin
        (incf integration-counter)
        (process-numbers items)))

; Execute the program

(run-process '(1 2 3 4 5 6))