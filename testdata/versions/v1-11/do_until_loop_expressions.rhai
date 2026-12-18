// Rhai 1.11.0: loop expressions

let x = 10;

let result = do {
    x -= 1;
    if x == 5 { break x; }
} until x == 0;
print(result);