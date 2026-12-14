// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

extern crate kani;
use kani::collections::{HashMap, HashSet};

#[kani::proof]
#[kani::unwind(4)]
fn remove_from_any_map() {
    let mut map: HashMap<u8, u8, 2> = kani::any();
    let key = kani::any::<u8>();
    let old = map.get(&key).copied();
    let len = map.len();
    assert!(len <= 2);
    assert_eq!(map.remove(&key), old);
    assert_eq!(map.len() + usize::from(old.is_some()), len);
    assert!(!map.contains_key(&key));
    kani::cover!(len == 0, "empty");
    kani::cover!(len == 1, "one entry");
    kani::cover!(len == 2 && old.is_some(), "full with matching key");
}

#[kani::proof]
#[kani::unwind(4)]
fn retry_in_any_set() {
    let mut set: HashSet<u8, 2> = kani::any();
    let key = kani::any::<u8>();
    let len = set.len();
    let seen = set.contains(&key);
    if seen {
        assert!(!set.insert(key));
        assert_eq!(set.len(), len);
    }
    kani::cover!(len == 2 && seen, "retry at capacity");
    kani::cover!(len == 0, "empty");
}
