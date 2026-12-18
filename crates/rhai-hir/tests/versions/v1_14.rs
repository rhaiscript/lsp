use rhai_hir::Hir;
use rhai_rowan::Parser;

#[test]
#[ignore="is_def_fn is missing in the built in function"]
fn test_is_def_fn() {
    let src = r#"is_def_fn("MyType", "update", 2);"#;
    let mut hir = Hir::new();
    hir.add_source(&"test:///is_def_fn.rhai".parse().unwrap(), &Parser::new(src).parse_script().into_syntax());
    hir.resolve_all();
    assert!(hir.errors().is_empty(), "{:#?}", hir.errors());
}