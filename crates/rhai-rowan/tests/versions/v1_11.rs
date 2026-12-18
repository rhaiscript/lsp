use rhai_rowan::ast::{AstNode, Expr, ExprBreak, Rhai};
use rhai_rowan::Parser;
use rhai_rowan::syntax::SyntaxKind;

// `testdata/versions/v1-11/do_until_loop_expressions.rhai`
#[test]
#[ignore = "do loops not supported by the parser yet"]
fn test_do_until_loop_expressions() {
    let script = include_str!("../../../../testdata/versions/v1-11/do_until_loop_expressions.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = root.statements().nth(1).expect("the `let result` statement");

    let Some(Expr::Let(let_expr)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected `let result = ...`");
    };

    // TODO: This need to be Expr::DoUntil instead
    let Some(Expr::Loop(loop_expr)) = let_expr.expr() else {
        panic!("`let result =` is not a loop");
    };

    let brk = loop_expr.syntax().descendants().find_map(ExprBreak::cast).expect("a break");
    assert!(brk.expr().is_some(), "`break` has no value");
}

// `testdata/versions/v1-11/do_while_loop_expressions.rhai`
#[test]
#[ignore = "do while loops not supported by the parser yet"]
fn test_do_while_loop_expressions() {
    let script = include_str!("../../../../testdata/versions/v1-11/do_while_loop_expressions.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = root.statements().nth(1).expect("the `let result` statement");
    // TODO: This need to be Expr::DoWhile instead
    let Some(Expr::Let(let_expr)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected `let result = ...`");
    };
    let Some(Expr::Loop(loop_expr)) = let_expr.expr() else {
        panic!("`let result =` is not a loop");
    };

    let brk = loop_expr.syntax().descendants().find_map(ExprBreak::cast).expect("a break");
    assert!(brk.expr().is_some(), "`break` has no value");
}

// `testdata/versions/v1-11/for_loop_expressions.rhai`
#[test]
fn test_for_loop_expressions() {
    let script = include_str!("../../../../testdata/versions/v1-11/for_loop_expressions.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = root.statements().nth(0).expect("the `let result` statement");

    let Some(Expr::Let(let_expr)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected `let result = ...`");
    };
    let Some(Expr::For(loop_expr)) = let_expr.expr() else {
        panic!("`let result =` is not a for loop");
    };

    let brk = loop_expr.syntax().descendants().find_map(ExprBreak::cast).expect("a break");
    assert!(brk.expr().is_some(), "`break` has no value");
}

// `testdata/versions/v1-11/loop_expressions.rhai`
#[test]
fn test_loop_expressions() {
    let script = include_str!("../../../../testdata/versions/v1-11/loop_expressions.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = root.statements().nth(1).expect("the `let result` statement");

    let Some(Expr::Let(let_expr)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected `let result = ...`");
    };
    let Some(Expr::Loop(loop_expr)) = let_expr.expr() else {
        panic!("`let result =` is not a loop");
    };

    let brk = loop_expr.syntax().descendants().find_map(ExprBreak::cast).expect("a break");
    assert!(brk.expr().is_some(), "`break` has no value");
}

// `testdata/versions/v1-11/while_loop_expressions.rhai`
#[test]
fn test_while_loop_expressions() {
    let script = include_str!("../../../../testdata/versions/v1-11/while_loop_expressions.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = root.statements().nth(1).expect("the `let result` statement");

    let Some(Expr::Let(let_expr)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected `let result = ...`");
    };
    let Some(Expr::While(while_loop_expr)) = let_expr.expr() else {
        panic!("`let result =` is not a while loop");
    };

    let brk = while_loop_expr.syntax().descendants().find_map(ExprBreak::cast).expect("a break");
    assert!(brk.expr().is_some(), "`break` has no value");
}

// `testdata/versions/v1-11/normal_loop_expressions.rhai`
#[test]
fn test_normal_loop_expressions() {
    let script = include_str!("../../../../testdata/versions/v1-11/normal_loop_expressions.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let root = Rhai::cast(parse.into_syntax()).unwrap();
    let stmt = root.statements().nth(0).expect("the `let result` statement");

    let Some(Expr::Let(let_expr)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected `let result = ...`");
    };
    let Some(Expr::Loop(loop_expr)) = let_expr.expr() else {
        panic!("`let result =` is a loop");
    };

    let brk = loop_expr.syntax().descendants().find_map(ExprBreak::cast).expect("There is a `break` in the loop");
    assert!(brk.expr().is_none(), "There should be a `break` in loop");

    let stmt = root.statements().nth(2).expect("the `result = ...` statement");

    let Some(Expr::Binary(assign)) = stmt.item().and_then(|item| item.expr()) else {
        panic!("expected `result = ...`");
    };
    assert_eq!(
        assign.op_token().map(|t| t.kind()),
        Some(SyntaxKind::OP_ASSIGN),
        "result is an assignment"
    );

    let Some(Expr::While(while_expr)) = assign.rhs() else {
        panic!("`result =` is not a while loop");
    };
    assert!(
        while_expr.syntax().descendants().find_map(ExprBreak::cast).is_none(),
        "Does not contain a `break` in the while loop"
    );
}
