# SkyMap hashing performance — ad-hoc findings

Bottom line from a quick timing run: **hashing is not the bottleneck.** The measured
cost of insert/query/iterate is dominated by allocation and structural copying, not by
the routing hash. Hash-tuning should be deprioritized in favor of structural work.

## Method

- Throwaway binary compiled against the workspace `libsky_trie.rlib`.
- `rustc -O` (opt-level 2; a `--release` build would be opt-level 3, so these are a
  touch conservative), 200 000 ops per case, single run, `std::hint::black_box`.
- `u32` keys are `TrieValue::U32`; `bytes` keys are short `"key{n}"` strings.

## Numbers

| case                   | ns/op                        |
|------------------------|------------------------------|
| flat insert `u32`      | 1 541                        |
| flat query `u32`       | 157                          |
| deep insert `u32` ×5   | 1 831                        |
| deep query `u32` ×5    | 327                          |
| insert `bytes` (short) | 1 988                        |
| query `bytes` (short)  | 164                          |
| `query_all` 200k keys  | 11.8 ms/call — **59 ns/key** |

## Findings

1. **Insert is clone/alloc bound, not hash bound.** ~1.5–2 µs/op comes from
   `Base::insert_slot`/`replace_slot`, which `self.slots.clone()` (up to 32 `Slot`s) and
   allocate a fresh `Arc<Base>` on every node along the write path. Hashing an 8-byte
   `u32` is a small fraction of that.
2. **Query is traversal bound.** 157–327 ns is walking the tree and dereferencing `Arc`s.
   Swapping SipHash for a fast mixer would shift it by ~10–20 ns (low single-digit %).
3. **Iteration is allocation bound.** `query_all` at ~59 ns/key stems from
   `Slot::query_key_values` allocating a one-element `Vec` per leaf (`vec![key_value]`)
   plus recursive `extend` and key/value reconstruction. This matters because sky-db's
   read path (`list_entities`, `ev_iter`, `facts_for_*`) leans on `.query_all()`.
4. **`bytes` keys are a wash today.** Query `bytes` is 164 ns vs 157 ns for `u32` (a 7 ns
   gap despite a longer key and an extra alloc), and `bytes` insert is ~450 ns above
   `u32` — allocation, not hash.

## Pivot

If SkyMap throughput is the goal, the levers that actually move these numbers are
structural, not hashing:

- Stream results instead of materializing `Vec`s in iteration (cuts the per-leaf `Vec`
  and `extend`; the 59 ns/key should drop toward single digits).
- Avoid full node clones on insert (CHAMP-style persistent nodes / copy-on-write
  `Arc`, or a fixed 32-entry array) instead of cloning `Vec<Slot>` per write.
- `Arc<TrieValue>` keys only if long `bytes` keys become common (short keys indicate a
  wash).

If hashing is revisited later, the ranking is: widen the cached hash to 64 bits and peel
12 chunks (near-free), then a faster hasher, then per-key fingerprint + level mixer for
large/`Trie` keys — but only after the structural costs above are addressed.
