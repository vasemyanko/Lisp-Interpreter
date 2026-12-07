; Test strings inside loaded files

(set loaded-greeting "Hello world!")

(def greet (name)
    (concat "Hello, " name "!"))

(def first-three (text)
    (substring text 0 3))

(greet "Rust")