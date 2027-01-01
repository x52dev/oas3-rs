//! Compatibility tests for the optional deser integration.

#![cfg(feature = "deser-0_10")]

use oas3::Spec;

#[test]
fn document_matches_serde() {
    let input = r#"{"openapi":"3.1.1","info":{"title":"test","version":"1"},"paths":{"/z":{},"/a":{}},"components":{"schemas":{"Disabled":false}},"x-extra":{"count":3}}"#;
    let document: Spec = deser_json::from_str(input).unwrap();
    assert_eq!(document, oas3::from_json(input).unwrap());

    let output = deser_json::to_string(&document).unwrap();
    assert_eq!(output, serde_json::to_string(&document).unwrap());
}

#[test]
fn rejects_missing_info() {
    assert!(deser_json::from_str::<Spec>(r#"{"openapi":"3.1.1"}"#).is_err());
}

#[test]
fn generic_models_accept_serde_values() {
    type Examples = oas3::Map<String, oas3::spec::ObjectOrReference<serde_json::Value>>;

    let input = r##"{"inline":true,"reference":{"$ref":"#/components/examples/Shared"}}"##;
    let examples: Examples = deser_json::from_str(input).unwrap();
    assert_eq!(deser_json::to_string(&examples).unwrap(), input);
}
