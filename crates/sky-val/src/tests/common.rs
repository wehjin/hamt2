use crate::{SkyValue, bool, bytes, int, keyno, keyword, map, nil, string};
use std::hash::{DefaultHasher, Hash, Hasher};

/// Representative distinct values covering every `SkyValue` variant, including
/// cross-variant "similar payload" cases (`keyno(0)` vs `int(0)` vs `bool(false)`
/// vs `Nil`). The exhaustive match makes adding a new variant a compile error
/// here, prompting a new sample before any consolidated test silently misses it.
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
        map(()),
        map(()).insert(keyno(1), keyno(1)),
        nil(),
    ];
    assert_all_variants_covered(&samples);
    samples
}

/// Structural hash of a value via a fixed-seed `DefaultHasher`.
pub fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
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
