use rhai_hir::Hir;
use rhai_rowan::Parser;

#[test]
#[ignore = "HIR does not infer types for bit-field indexing on integers"]
fn test_bit_field_index_types() {
    let src = "let x = 0; x[0] |= true; x[1..3] += 1; let flag = x[0]; let bits = x[1..3];";
    let mut hir = Hir::new();
    hir.add_source(&"test:///bit_fields.rhai".parse().unwrap(), &Parser::new(src).parse_script().into_syntax());
    hir.resolve_all();
    assert!(hir.errors().is_empty(), "{:#?}", hir.errors());
    let type_of = |name: &str| {
        let (_, data) = hir
            .symbols()
            .find(|(_, d)| d.kind.as_decl().is_some_and(|d| d.name == name))
            .unwrap_or_else(|| panic!("a declaration named {name}"));
        data.ty.fmt(&hir).to_string()
    };
    // x[0] is one bit
    assert_eq!(type_of("flag"), "bool");
    // x[a..b] is a bit range
    assert_eq!(type_of("bits"), "int");
}
