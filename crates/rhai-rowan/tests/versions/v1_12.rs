use logos::Logos;
use rhai_rowan::ast::{AstNode, Expr, Rhai};
use rhai_rowan::Parser;
use rhai_rowan::syntax::SyntaxKind;

// `testdata/versions/v1-12/not_in.rhai`
#[test]
#[ignore = "!in operator not supported"]
fn test_not_in() {
    let script = include_str!("../../../../testdata/versions/v1-12/not_in.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = root.statements().next().expect("one statement");

    let Some(Expr::Binary(eq)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected a binary expression");
    };

    assert_eq!(eq.op_token().map(|t| t.text().to_string()).as_deref(), Some("=="), "Binary expression token should be `==`");

    let Some(Expr::Binary(not_in)) = eq.lhs() else {
        panic!("the `!in` expression on the left hand side");
    };
    assert_eq!(not_in.op_token().map(|t| t.text().to_string()).as_deref(), Some("!in"));
}

#[ignore = "`!in` is not a reserved symbol yet"]
#[test]
fn reserve_not_in() {
    let mut lexer = SyntaxKind::lexer("!in");
    let first = lexer.next();
    let second = lexer.next();
    assert!(first.is_some());
    assert_eq!(second, None, "First syntax kind: {first:?}, Second syntax kind: {second:?}");
}


// `testdata/versions/v1-12/array_filter.rhai`
#[test]
fn test_array_filter() {
    let script = include_str!("../../../../testdata/versions/v1-12/array_filter.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    stmt.next();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `a.`
    let Some(Expr::Binary(inner_expr)) = expr_call.expr() else {
        panic!("expression should be `a.filter`");
    };
    // `a.filter`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("filter"));

    let expr_args: Vec<Expr> = expr_call.arg_list().expect("filter arguments").arguments().collect();
    let [Expr::Closure(closure)] = expr_args.as_slice() else {
        panic!("filter function need one arguments, got {expr_args:#?}");
    };
    assert_eq!(closure.param_list().map(|p| p.params().count()), Some(0), "closure has not arguments");
}

// `testdata/versions/v1-12/array_find.rhai`
#[test]
fn test_array_find() {
    let script = include_str!("../../../../testdata/versions/v1-12/array_find.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    stmt.next();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call ) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `a.`
    let Some(Expr::Binary(inner_expr))  = expr_call.expr() else {
        panic!("expression should be `a.find`");
    };
    // `a.find`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("find"));

    let expr_args: Vec<Expr> = expr_call.arg_list().expect("find arguments").arguments().collect();
    let [Expr::Closure(closure)] = expr_args.as_slice() else {
        panic!("find function need one arguments, got {expr_args:#?}");
    };
    assert_eq!(closure.param_list().map(|p| p.params().count()), Some(0), "closure has not arguments");
}

// `testdata/versions/v1-12/array_find_map.rhai`
#[test]
fn test_array_find_map() {
    let script = include_str!("../../../../testdata/versions/v1-12/array_find_map.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call ) = expr else {
        panic!("expected an expression call, got {expr:#?}");
    };
    // `a.`
    let Some(Expr::Binary(inner_expr))  = expr_call.expr() else {
        panic!("expression should be `a.find_map`");
    };
    // `a.find_map`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("find_map"));

    let expr_args: Vec<Expr> = expr_call.arg_list().expect("find_map arguments").arguments().collect();
    let [Expr::Closure(closure)] = expr_args.as_slice() else {
        panic!("find_map function need one arguments, got {expr_args:#?}");
    };
    assert_eq!(closure.param_list().map(|p| p.params().count()), Some(1), "closure has one argument");
}

// `testdata/versions/v1-12/array_index_of.rhai`
#[test]
fn test_array_index_of() {
    let script = include_str!("../../../../testdata/versions/v1-12/array_index_of.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    stmt.next();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call ) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `a.`
    let Some(Expr::Binary(inner_expr))  = expr_call.expr() else {
        panic!("expression should be `a.index_of`");
    };
    // `a.index_of`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("index_of"));

    let expr_args: Vec<Expr> = expr_call.arg_list().expect("index_of arguments").arguments().collect();
    let [Expr::Closure(closure)] = expr_args.as_slice() else {
        panic!("index_of function need one argument, got {expr_args:#?}");
    };
    assert_eq!(closure.param_list().map(|p| p.params().count()), Some(0), "closure has no argument");
}


// `testdata/versions/v1-12/array_map.rhai`
#[test]
fn test_array_map() {
    let script = include_str!("../../../../testdata/versions/v1-12/array_map.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }

    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    stmt.next();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call ) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `a.`
    let Some(Expr::Binary(inner_expr))  = expr_call.expr() else {
        panic!("expression should be `a.map`");
    };
    // `a.map`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("map"));

    let expr_args: Vec<Expr> = expr_call.arg_list().expect("map arguments").arguments().collect();
    let [Expr::Closure(closure)] = expr_args.as_slice() else {
        panic!("map function need one argument, got {expr_args:#?}");
    };
    assert_eq!(closure.param_list().map(|p| p.params().count()), Some(0), "closure has no argument");
}

// `testdata/versions/v1-12/array_reduce.rhai`
#[test]
fn test_array_reduce() {
    let script = include_str!("../../../../testdata/versions/v1-12/array_reduce.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }

    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    stmt.next();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call ) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `a.`
    let Some(Expr::Binary(inner_expr))  = expr_call.expr() else {
        panic!("expression should be `a.reduce`");
    };
    // `a.reduce`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("reduce"));

    let expr_args: Vec<Expr> = expr_call.arg_list().expect("reduce arguments").arguments().collect();
    let [Expr::Closure(closure), Expr::Lit(_)] = expr_args.as_slice() else {
        panic!("reduce function need two argument, got {expr_args:#?}");
    };
    assert_eq!(closure.param_list().map(|p| p.params().count()), Some(1), "closure has one argument");
}

// `testdata/versions/v1-12/array_for_each.rhai`
#[test]
fn test_array_for_each() {
    let script = include_str!("../../../../testdata/versions/v1-12/array_for_each.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }

    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    stmt.next();
    let expr = stmt.next().unwrap().item().expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call ) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `a.`
    let Some(Expr::Binary(inner_expr))  = expr_call.expr() else {
        panic!("expression should be `a.for_each`");
    };
    // `a.for_each`
    let Some(Expr::Ident(method)) = inner_expr.rhs() else {
        panic!("method should be an identifier");
    };
    assert_eq!(method.ident_token().map(|t| t.text().to_string()).as_deref(), Some("for_each"));

    let expr_args: Vec<Expr> = expr_call.arg_list().expect("for_each arguments").arguments().collect();
    let [Expr::Closure(closure)] = expr_args.as_slice() else {
        panic!("for_each function need one argument, got {expr_args:#?}");
    };
    assert_eq!(closure.param_list().map(|p| p.params().count()), Some(0), "closure has 0 argument");
}