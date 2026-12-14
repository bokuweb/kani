# Bounded collection models

This fork provides `kani::collections::HashMap<K, V, N>` and
`kani::collections::HashSet<K, N>` for checking application logic with at most
`N` live keys. Select them explicitly in a harness. No flag is required.
Imports of `std::collections` keep their usual meaning.

## Check a retry

```rust
extern crate kani;
use kani::collections::HashSet;

#[kani::proof]
#[kani::unwind(4)]
fn retry() {
    let id: u64 = kani::any();
    let mut seen = HashSet::<u64, 2>::new();
    assert!(seen.insert(id));
    assert!(!seen.insert(id));
    assert_eq!(seen.len(), 1);
}
```

For application code, put the required operations behind a trait. Implement it
for the production collection and the model. Call the same generic function in
both builds. A function that takes a concrete standard library type still needs
an adapter or a change to its signature.

## Choose a bound

Start empty with `new()`, or use `kani::any()` for arbitrary initial contents
when keys and values implement `Arbitrary`. The generator makes up to `N`
optional insertions. Equal keys can reduce the final size.

Inserting a fresh key at capacity fails the check with
`collection model capacity exceeded`. Updating an existing key still works.
Removal frees a slot. A zero bound permits only empty collections.
Loop unwinding is a separate bound. Allow at least `N + 1` iterations for the
slot scans, then account for loops in the caller and key comparisons.

| Type | Operations |
| --- | --- |
| Both | `new`, `default`, `len`, `is_empty`, `clear`, `insert`, `remove` |
| Map | `get`, `get_mut`, `contains_key` |
| Set | `contains` |

Map insertion keeps the original equal key and returns the old value.
Set insertion returns whether the key was absent. Borrowed lookups require
consistent equality between stored and borrowed keys.

## Interpret a successful check

The map scans a fixed array of optional key-value pairs. The set uses the map
with unit values. Both require well-behaved equality. The model omits hashing,
random initialization, allocation, bucket layout, iteration order, and the
timing and order of drops. Side effects in equality, hashing, or destructors
can invalidate the correspondence. A proof covers the caller instantiated
with this model. Check the production adapter separately.

## Reproduce the evaluation

From a development build with CBMC on PATH, run these commands at the
repository root.

```sh
cargo test -p kani --features concrete_playback collections::tests
./scripts/kani tests/kani/Collections/initial_state.rs --output-format terse
./scripts/kani tests/kani/Collections/operations.rs --output-format terse
PATH="$PWD/scripts:$PATH" cargo run -p compiletest -- --suite expected --mode expected collection_capacity
```

The native tests compare both models to the standard collections after every
prefix of 2,401 four-operation histories over two keys. Separate tests check
key identity and capacity. The Kani harnesses cover arbitrary starting states
and specific operation sequences with symbolic keys. The expected-failure
test checks that a new key over the bound fails visibly.

For a concrete comparison, run the same symbolic operations with a deterministic
standard hash builder. This avoids OS randomness while retaining the standard
table implementation.

```sh
work=$(mktemp -d)
sed -e 's/use kani::collections::{HashMap, HashSet};/use std::collections::{HashMap, HashSet}; use std::hash::{BuildHasherDefault, DefaultHasher};/' \
    -e 's/, 2>::new()/, BuildHasherDefault<DefaultHasher>>::default()/g' \
    tests/kani/Collections/operations.rs > "$work/operations.rs"
./scripts/kani -Z unstable-options --harness-timeout 45s --output-format terse "$work/operations.rs"
```

A timeout leaves the result unknown. A smaller model can also miss defects
specific to the standard implementation.
