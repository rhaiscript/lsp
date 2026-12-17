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