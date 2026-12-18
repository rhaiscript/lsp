use rhai_rowan::ast::{AstNode, Expr, Rhai};
use rhai_rowan::Parser;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn test_number_min() {
    let script = include_str!("../../../../testdata/versions/v1-13/number_min.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    let expr = stmt
        .next()
        .unwrap()
        .item()
        .expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `1.`
    let Some(Expr::Binary(inner_expr)) = expr_call.expr() else {
        panic!("expression should be `1.min`");
    };
    // `1.min`
    assert_eq!(expr_ident_text(inner_expr.rhs()).as_deref(), Some("min"));
    let expr_args: Vec<Expr> = expr_call
        .arg_list()
        .expect("find arguments")
        .arguments()
        .collect();
    let [Expr::Lit(literal)] = expr_args.as_slice() else {
        panic!("find function need one arguments, got {expr_args:#?}");
    };
    let value = literal
        .lit()
        .expect("find literal token")
        .lit_token()
        .expect("Should have a token")
        .text()
        .parse::<i64>()
        .unwrap();
    assert_eq!(value, 2);
}

#[test]
fn test_number_max() {
    let script = include_str!("../../../../testdata/versions/v1-13/number_max.rhai");
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    let expr = stmt
        .next()
        .unwrap()
        .item()
        .expect("an item")
        .expr()
        .expect("an expression");
    let Expr::Call(expr_call) = expr else {
        panic!("expected a expression call, got {expr:#?}");
    };
    // `1.`
    let Some(Expr::Binary(inner_expr)) = expr_call.expr() else {
        panic!("expression should be `1.max`");
    };
    // `1.max`
    assert_eq!(expr_ident_text(inner_expr.rhs()).as_deref(), Some("max"));
    let expr_args: Vec<Expr> = expr_call
        .arg_list()
        .expect("find arguments")
        .arguments()
        .collect();
    let [Expr::Lit(literal)] = expr_args.as_slice() else {
        panic!("find function need one arguments, got {expr_args:#?}");
    };
    let value = literal
        .lit()
        .expect("find literal token")
        .lit_token()
        .expect("Should have a token")
        .text()
        .parse::<i64>()
        .unwrap();
    assert_eq!(value, 2);
}

fn expr_ident_text(expr: Option<Expr>) -> Option<String> {
    match expr {
        Some(Expr::Ident(ident)) => ident.ident_token().map(|t| t.text().to_string()),
        _ => None,
    }
}
#[test]
fn test_complex_indexing_doting_chains() {
    let script = "a[b][c[d]].e";
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    let expr = stmt
        .next()
        .unwrap()
        .item()
        .expect("an item")
        .expr()
        .expect("an expression");
    // Binary(a[b][c[d]], e)
    let Expr::Binary(expr_binary) = expr else {
        panic!("expected a expression binary, got {expr:#?}");
    };
    let lhs = expr_binary.lhs().expect("find a[b][c[d]]");
    let op = expr_binary.op_token();
    assert_eq!(op.map(|t| t.text().to_string()).as_deref(), Some("."));
    let rhs = expr_binary.rhs();
    assert_eq!(expr_ident_text(rhs).as_deref(), Some("e"));

    // Index(Index(a,b),Index(c,d))
    let Expr::Index(expr_index) = lhs else {
        panic!("expected a expression index, got {lhs:#?}");
    };
    // a[b]
    let Some(Expr::Index(a_b)) = expr_index.base() else {
        panic!("base should be `a[b]`, got {:#?}", expr_index.base());
    };
    assert_eq!(expr_ident_text(a_b.base()).as_deref(), Some("a"));
    assert_eq!(expr_ident_text(a_b.index()).as_deref(), Some("b"));

    // [c[d]]
    let Some(Expr::Index(c_d)) = expr_index.index() else {
        panic!("index should be `c[d]`, got {:#?}", expr_index.index());
    };
    assert_eq!(expr_ident_text(c_d.base()).as_deref(), Some("c"));
    assert_eq!(expr_ident_text(c_d.index()).as_deref(), Some("d"));
}

#[test]
#[ignore = "foo.bar::baz should return parse error"]
fn test_proper_parse_error() {
    let script = "foo.bar::baz";
    let parse = Parser::new(script).parse_script();
    assert!(!parse.errors.is_empty(), "Should not parse: {:#?}", parse);
    let engine = rhai::Engine::new();
    let result = catch_unwind(AssertUnwindSafe(|| engine.compile(script)));
    assert!(
        result.is_ok(),
        "Rhai panicked instead of returning a parse error"
    );
    assert!(result.unwrap().is_err(), "Rhai should reject this script");
}

#[test]
fn test_expression_parses_correctly() {
    let script = "!inside";
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);

    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let mut stmt = rhai.statements();
    let expr = stmt
        .next()
        .unwrap()
        .item()
        .expect("an item")
        .expr()
        .expect("an expression");
    // Unary(!, inside), not `!in` followed by `side`
    let Expr::Unary(unary) = expr else {
        panic!("expected a express unary, got {expr:#?}");
    };
    assert_eq!(unary.op_token().unwrap().kind(), rhai_rowan::syntax::SyntaxKind::OP_NOT);
    assert_eq!(expr_ident_text(unary.expr()).as_deref(), Some("inside"));
}

#[test]
#[ignore = "rhai-rowan has no `!in` operator token"]
fn test_not_in_operator() {
    let script = "a !in b";
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let expr = rhai.statements().next().unwrap().item().unwrap().expr().unwrap();
    // Binary(a, !in, b): `!in` is one operator token
    let Expr::Binary(binary) = expr else {
        panic!("expected a expression binary, got {expr:#?}");
    };
    assert_eq!(binary.op_token().unwrap().text(), "!in");
    assert_eq!(expr_ident_text(binary.lhs()).as_deref(), Some("a"));
    assert_eq!(expr_ident_text(binary.rhs()).as_deref(), Some("b"));
}

#[test]
fn test_range_case_in_switch_match_floating_point() {
    let script = "switch 1.5 { 1..2 => true, _ => false } ";
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
}

#[test]
#[ignore = "`Engine::allow_loop_expressions` is still disabled"]
fn test_loop_expression_should_compile() {
    let script = "let result = loop { break 42; }";
    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
}

#[test]
#[ignore = "custom syntax symbol not supported"]
fn test_custom_syntax_symbol() {
    let script = "@ 1+2;";
    let mut engine = rhai::Engine::new();
    engine.register_custom_syntax(["@", "$expr$"], false, |context, inputs| {
        // runs 1+2
        context.eval_expression_tree(&inputs[0])
    }).expect("Custom syntax symbol must be registered");

    if let Err(err) = engine.compile(script) {
        panic!("not valid Rhai: {err}");
    }

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
}

#[test]
fn test_op_assign_to_bit_flags_shape() {
    let parse = Parser::new("x[0] |= true; x[1..3] += 1; x[1..=3] = 7;").parse_script();
    assert!(parse.errors.is_empty(), "{:#?}", parse);
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    use rhai_rowan::syntax::SyntaxKind::*;
    // (assignment op, range op inside `[..]`; None = plain bit index)
    let expected = [
        (OP_OR_ASSIGN, None),
        (OP_ADD_ASSIGN, Some(OP_RANGE)),
        (OP_ASSIGN, Some(OP_RANGE_INCLUSIVE)),
    ];
    assert_eq!(rhai.statements().count(), expected.len());
    for (stmt, (assign_op, range_op)) in rhai.statements().zip(expected) {
        let Some(Expr::Binary(assign)) = stmt.item().and_then(|i| i.expr()) else { panic!("{stmt:#?}") };
        let Some(Expr::Index(target)) = assign.lhs() else { panic!("{assign:#?}") };
        assert_eq!(assign.op_token().unwrap().kind(), assign_op);
        let actual_range_op = match target.index() {
            Some(Expr::Lit(_)) => None,
            Some(Expr::Binary(range)) => range.op_token().map(|t| t.kind()),
            other => panic!("unexpected index {other:#?}"),
        };
        assert_eq!(actual_range_op, range_op);
    }
}
