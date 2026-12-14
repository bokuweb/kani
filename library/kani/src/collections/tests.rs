// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use super::{HashMap, HashSet};
use std::collections::{HashMap as StdMap, HashSet as StdSet};
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
enum Op {
    Clear,
    Increment(u8),
    Insert(u8),
    Remove(u8),
}

#[test]
fn operation_prefixes_match_std() {
    use Op::*;
    let ops = [Clear, Increment(0), Increment(1), Insert(0), Insert(1), Remove(0), Remove(1)];
    for mut index in 0..ops.len().pow(4) {
        let history: [Op; 4] = std::array::from_fn(|_| {
            let op = ops[index % ops.len()];
            index /= ops.len();
            op
        });
        let mut map = HashMap::<_, _, 2>::default();
        let mut set = HashSet::<_, 2>::default();
        let mut std_map = StdMap::new();
        let mut std_set = StdSet::new();

        for (step, op) in history.into_iter().enumerate() {
            let prefix = &history[..=step];
            match op {
                Clear => {
                    map.clear();
                    std_map.clear();
                    set.clear();
                    std_set.clear();
                }
                Increment(key) => {
                    let actual = map.get_mut(&key);
                    let expected = std_map.get_mut(&key);
                    assert_eq!(actual, expected, "{prefix:?}");
                    if let (Some(actual), Some(expected)) = (actual, expected) {
                        *actual += 10;
                        *expected += 10;
                    }
                }
                Insert(key) => {
                    assert_eq!(map.insert(key, step), std_map.insert(key, step), "{prefix:?}");
                    assert_eq!(set.insert(key), std_set.insert(key), "{prefix:?}");
                }
                Remove(key) => {
                    assert_eq!(map.remove(&key), std_map.remove(&key), "{prefix:?}");
                    assert_eq!(set.remove(&key), std_set.remove(&key), "{prefix:?}");
                }
            }
            assert_eq!(map.len(), std_map.len(), "{prefix:?}");
            assert_eq!(map.is_empty(), std_map.is_empty(), "{prefix:?}");
            assert_eq!(set.len(), std_set.len(), "{prefix:?}");
            assert_eq!(set.is_empty(), std_set.is_empty(), "{prefix:?}");
            for key in [0, 1] {
                assert_eq!(map.get(&key), std_map.get(&key), "{prefix:?}, key {key}");
                assert_eq!(
                    map.contains_key(&key),
                    std_map.contains_key(&key),
                    "{prefix:?}, key {key}"
                );
                assert_eq!(set.contains(&key), std_set.contains(&key), "{prefix:?}, key {key}");
            }
        }
    }
}

#[test]
fn equal_keys_retain_the_original_allocation() {
    let original = Rc::new(String::new());
    let duplicate = Rc::new(String::with_capacity(16));
    let mut map = HashMap::<_, _, 1>::new();
    let mut set = HashSet::<_, 1>::new();
    assert_eq!(map.insert(Rc::clone(&original), 1), None);
    assert!(set.insert(Rc::clone(&original)));
    assert_eq!(map.insert(Rc::clone(&duplicate), 2), Some(1));
    assert!(!set.insert(Rc::clone(&duplicate)));

    assert_eq!(Rc::strong_count(&original), 3);
    assert_eq!(Rc::strong_count(&duplicate), 1);
    assert_eq!(map.remove(duplicate.as_ref()), Some(2));
    assert_eq!(Rc::strong_count(&original), 2);
    set.clear();
    assert_eq!(Rc::strong_count(&original), 1);
}

#[test]
#[should_panic(expected = "collection model capacity exceeded")]
fn zero_capacity_map_rejects_insert() {
    HashMap::<_, _, 0>::new().insert(0, 0);
}

#[test]
#[should_panic(expected = "collection model capacity exceeded")]
fn zero_capacity_set_rejects_insert() {
    HashSet::<_, 0>::new().insert(0);
}

#[test]
#[should_panic(expected = "collection model capacity exceeded")]
fn full_map_rejects_fresh_key() {
    let mut map = HashMap::<_, _, 1>::new();
    map.insert(0, 0);
    map.insert(1, 0);
}

#[test]
#[should_panic(expected = "collection model capacity exceeded")]
fn full_set_rejects_fresh_key() {
    let mut set = HashSet::<_, 1>::new();
    set.insert(0);
    set.insert(1);
}
