; Functional programming library

(def fp-square (x)
    (mul x x))

(def fp-even (x)
    (eq? (rem x 2) 0))

(def fp-sum (items)
    (reduce (lambda (a b) (add a b)) 0 items))

(def fp-squares (items)
    (map fp-square items))

(def fp-evens (items)
    (filter fp-even items))

(def fp-sum-even-squares (items)
    (fp-sum (fp-squares (fp-evens items))))

(fp-sum-even-squares '(1 2 3 4 5 6))