use sky_val::{SkyValue, bool, bytes, empty_map, int, keyno, keyword, nil, string};

/// Representative distinct values covering every `SkyValue` variant, including
/// cross-variant "similar payload" cases (`keyno(0)` vs `int(0)` vs `bool(false)`
/// vs `Nil`). The exhaustive match makes adding a new variant a compile error
/// here, prompting a new sample before any consolidated test silently misses it.
#[allow(dead_code)]
pub fn sample_values() -> Vec<SkyValue> {
    let samples = vec![
        keyno(0),
        keyno(1),
        keyno(42),
        bytes(b""),
        bytes(b"sample"),
        keyword(""),
        keyword("sample"),
        keyword("person/name"),
        string(""),
        string("sample"),
        string("héllo"),
        bool(false),
        bool(true),
        int(0),
        int(1),
        int(42),
        int(-1),
        int(i64::MIN),
        int(i64::MAX),
        empty_map(),
        empty_map().insert(keyno(1), keyno(1)),
        nil(),
    ];
    assert_all_variants_covered(&samples);
    samples
}

/// Leaf variants: everything except `Map` and `Nil`. Derived from
/// `sample_values()` via an exhaustive match so new variants must be
/// classified here.
#[allow(dead_code)]
pub fn sample_leaf_values() -> Vec<SkyValue> {
    sample_values()
        .into_iter()
        .filter(|value| match value {
            SkyValue::Keyno(_) => true,
            SkyValue::Map(_) => false,
            SkyValue::Bytes(_) => true,
            SkyValue::Keyword(_) => true,
            SkyValue::String(_) => true,
            SkyValue::Integer(_) => true,
            SkyValue::Bool(_) => true,
            SkyValue::Nil => false,
        })
        .collect()
}

fn assert_all_variants_covered(samples: &[SkyValue]) {
    for value in samples {
        match value {
            SkyValue::Keyno(_) => {}
            SkyValue::Map(_) => {}
            SkyValue::Bytes(_) => {}
            SkyValue::Keyword(_) => {}
            SkyValue::String(_) => {}
            SkyValue::Integer(_) => {}
            SkyValue::Bool(_) => {}
            SkyValue::Nil => {}
        }
    }
}
