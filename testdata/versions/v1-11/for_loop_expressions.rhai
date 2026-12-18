// Rhai 1.11.0: loop expressions

let result = for x in 0..10 {
    if x == 5 { break x; }
};
print(result);