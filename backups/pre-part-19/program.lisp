; hello world

(set loaded-number 10)

(def square (x)
    (mul x x))

(def cube (x)
    (mul x (mul x x)))

(def factorial (n)
    (if (lt n 2)
        1
        (mul n (factorial (sub n 1)))))

(print (square 5))
(print (cube 3))
(print (factorial 5))