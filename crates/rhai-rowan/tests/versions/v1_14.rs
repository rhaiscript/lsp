use rhai_rowan::ast::{AstNode, Rhai};
use rhai_rowan::Parser;

#[test]
#[ignore = "typed `this` methods (`fn Type.name()`) are not supported by the parser"]
fn test_require_specific_type_to_this_pointer() {
    let script = "fn MyType.do_update(x, y) {this.update(x * y);}" ;

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty());
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
}

#[test]
fn test_expression_parse_correctly() {
    let script = "(v[0].func()).prop" ;

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty());
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
}

#[test]
fn test_is_shared_reserved_keyword() {
    let script = "is_shared" ;

    let parse = Parser::new(script).parse_script();
    assert!(parse.errors.is_empty());
    if let Err(err) = rhai::Engine::new().compile(script) {
        panic!("not valid Rhai: {err}");
    }
    let rhai = Rhai::cast(parse.into_syntax()).unwrap();
    let expr = rhai.statements().next().unwrap().item().unwrap().expr().unwrap();
    assert!(expr.syntax().kind().is_reserved_keyword());
}
