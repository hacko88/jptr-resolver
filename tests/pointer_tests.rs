use jptr::json;
use jptr::pointer::{parse_pointer, resolve, PointerError};

fn document() -> json::Value {
    json::parse(
        r#"{"items":[{"name":"alpha"},{"name":"beta"}],"a/b":7,"nested":{"~key":true}}"#,
    )
    .expect("fixture parses")
}

fn lookup(pointer: &str) -> Result<json::Value, PointerError> {
    let tokens = parse_pointer(pointer)?;
    resolve(&document(), &tokens).cloned()
}

#[test]
fn empty_pointer_returns_document() {
    let value = lookup("").expect("root resolves");
    assert_eq!(value.type_name(), "object");
}

#[test]
fn walks_objects_and_arrays() {
    let value = lookup("/items/1/name").expect("path resolves");
    assert_eq!(value, json::Value::String("beta".to_string()));
}

#[test]
fn decodes_escaped_tokens() {
    let value = lookup("/a~1b").expect("escaped slash resolves");
    assert_eq!(value, json::Value::Number(7.0));
    let value = lookup("/nested/~0key").expect("escaped tilde resolves");
    assert_eq!(value, json::Value::Bool(true));
}

#[test]
fn rejects_pointer_without_leading_slash() {
    assert_eq!(parse_pointer("items/0"), Err(PointerError::MissingSlash));
}

#[test]
fn reports_missing_members() {
    match lookup("/items/5") {
        Err(PointerError::MissingToken { token }) => assert_eq!(token, "5"),
        other => panic!("unexpected result: {:?}", other),
    }
}

#[test]
fn reports_scalar_indexing() {
    match lookup("/a~1b/0") {
        Err(PointerError::NotContainer { found, .. }) => assert_eq!(found, "number"),
        other => panic!("unexpected result: {:?}", other),
    }
}
