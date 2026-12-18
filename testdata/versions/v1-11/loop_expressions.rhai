// Rhai 1.11.0: loop expressions

let x = 10;

let result = loop {
    x -= 1;
    if x == 5 { break x; }
};
print(result);
