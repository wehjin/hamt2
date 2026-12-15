use crate::{Base, MapBase, SkyMap, SkyValue, Slot};
use std::sync::Arc;

impl IntoIterator for SkyMap {
    type Item = (SkyValue, SkyValue);
    type IntoIter = SkyMapIterator;

    fn into_iter(self) -> Self::IntoIter {
        SkyMapIterator::from_trie(self)
    }
}

pub struct SkyMapIterator {
    jobs: Vec<Job>,
}

impl Iterator for SkyMapIterator {
    type Item = (SkyValue, SkyValue);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(mut job) = self.jobs.pop() {
            let slot = job.base.as_ref()[job.slot_offset].clone();
            match slot {
                Slot::KeyValue(key_value) => {
                    let kv = key_value.to_pair();
                    if job.next() {
                        self.jobs.push(job);
                    }
                    return Some(kv);
                }
                Slot::MapBase(lower_map_base) => {
                    let lower_job = Job::start(&lower_map_base);
                    if job.next() {
                        self.jobs.push(job);
                    }
                    if let Some(lower_job) = lower_job {
                        self.jobs.push(lower_job);
                    }
                }
            }
        }
        None
    }
}

impl SkyMapIterator {
    fn from_trie(trie: SkyMap) -> Self {
        let jobs = Job::start(&trie.root).into_iter().collect();
        Self { jobs }
    }
}

#[cfg(test)]
impl SkyMapIterator {
    pub fn keynos(self) -> impl Iterator<Item = (SkyValue, u32)> {
        self.filter_map(|(k, v)| match v {
            SkyValue::Keyno(v) => Some((k, v)),
            SkyValue::Map(_) => None,
            SkyValue::Bytes(_) => None,
            SkyValue::Keyword(_) => None,
            SkyValue::String(_) => None,
            SkyValue::Integer(_) => None,
            SkyValue::Bool(_) => None,
            SkyValue::Nil => None,
        })
    }
    pub fn tries(self) -> impl Iterator<Item = (SkyValue, SkyMap)> {
        self.filter_map(|(k, v)| match v {
            SkyValue::Keyno(_) => None,
            SkyValue::Map(v) => Some((k, v)),
            SkyValue::Bytes(_) => None,
            SkyValue::Keyword(_) => None,
            SkyValue::String(_) => None,
            SkyValue::Integer(_) => None,
            SkyValue::Bool(_) => None,
            SkyValue::Nil => None,
        })
    }
}

struct Job {
    slot_offset: usize,
    slot_count: usize,
    base: Arc<Base>,
}

impl Job {
    fn start(map_base: &MapBase) -> Option<Self> {
        let slot_count = map_base.map.slot_count();
        if slot_count == 0 {
            None
        } else {
            Some(Self {
                slot_offset: 0,
                slot_count,
                base: map_base.base.clone(),
            })
        }
    }

    fn next(&mut self) -> bool {
        self.slot_offset += 1;
        self.slot_offset < self.slot_count
    }
}
