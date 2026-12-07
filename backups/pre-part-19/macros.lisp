; Standard macro library

; Conditional execution

(defmacro when (condition body)
    (list 'if condition body ()))

(defmacro unless (condition body)
    (list 'if condition () body))

(defmacro if-not (condition first second)
    (list 'if condition second first))

; Variable modification

(defmacro incf (variable)
    (list 'set variable
        (list 'add variable 1)))

(defmacro decf (variable)
    (list 'set variable
        (list 'sub variable 1)))

; Sequential execution

(defmacro begin (first second)
    (list 'car
        (list 'cdr
            (list 'list first second))))

; Exchange variable values

(defmacro swap (a b)
    (list 'let
        (list
            (list 'swap-temp-a a)
            (list 'swap-temp-b b))
        (list 'begin
            (list 'set a 'swap-temp-b)
            (list 'set b 'swap-temp-a))))

; Successful library loading

T