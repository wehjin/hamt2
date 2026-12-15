mod common;

use common::sample_values;
use sky_val::{SkyValue, bytes, keyword, string};

#[test]
fn keyword_constructs_the_variant() {
    assert_eq!(keyword(""), SkyValue::Keyword(String::new()));
    assert_eq!(keyword("name"), SkyValue::Keyword("name".into()));
    assert_eq!(
        keyword("person/name"),
        SkyValue::Keyword("person/name".into())
    );
    assert_eq!(
        keyword(String::from("owned")),
        SkyValue::Keyword(String::from("owned"))
    );
    // A keyword is distinct from a string or bytes with the same text.
    assert_ne!(keyword("name"), string("name"));
    assert_ne!(keyword("name"), bytes(b"name"));
}

#[test]
fn as_keyword_returns_the_str() {
    assert_eq!(keyword("name").as_keyword(), Some("name"));
    assert_eq!(keyword("").as_keyword(), Some(""));
    for sample in sample_values() {
        assert_eq!(
            sample.as_keyword().is_some(),
            matches!(sample, SkyValue::Keyword(_))
        );
    }
}
