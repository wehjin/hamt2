use sky_val::{SkyValue, bool, empty_map, int, string};

/// Representative distinct values covering every `SkyValue` variant, including
/// cross-variant "similar payload" cases (`U32(0)` vs `int(0)` vs `bool(false)`
/// vs `Nil`). The exhaustive match makes adding a new variant a compile error
/// here, prompting a new sample before any consolidated test silently misses it.
#[allow(dead_code)]
pub fn sample_values() -> Vec<SkyValue> {
    let samples = vec![
        SkyValue::U32(0),
        SkyValue::U32(1),
        SkyValue::U32(42),
        SkyValue::from_bytes(Vec::new()),
        SkyValue::from_bytes(b"sample".as_slice()),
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
        empty_map().insert(1, 1u32),
        SkyValue::Nil,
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
            SkyValue::U32(_) => true,
            SkyValue::Map(_) => false,
            SkyValue::Bytes(_) => true,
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
            SkyValue::U32(_) => {}
            SkyValue::Map(_) => {}
            SkyValue::Bytes(_) => {}
            SkyValue::String(_) => {}
            SkyValue::Integer(_) => {}
            SkyValue::Bool(_) => {}
            SkyValue::Nil => {}
        }
    }
}
