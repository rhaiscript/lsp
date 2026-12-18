// Rhai 1.11.0: loop expressions

let result = loop { break; };

let x = 3;
result = while x > 0 { x -= 1; };