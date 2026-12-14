// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

extern crate kani;
use kani::collections::{HashMap, HashSet};

#[kani::proof]
#[kani::unwind(5)]
fn map_update_then_remove() {
    let [a, b, c]: [u64; 3] = kani::any();
    let [x, y, z]: [u64; 3] = kani::any();
    let mut m = HashMap::<_, _, 2>::new();
    assert_eq!(m.insert(a, x), None);
    assert_eq!(m.insert(b, y), (a == b).then_some(x));
    assert_eq!(m.get(&a), Some(if a == b { &y } else { &x }));
    assert_eq!(m.len(), if a == b { 1 } else { 2 });
    *m.get_mut(&a).unwrap() = z;
    assert_eq!(m.remove(&a), Some(z));
    assert_eq!(m.get(&b), (a != b).then_some(&y));
    assert_eq!(m.insert(c, x), (b != a && c == b).then_some(y));
    assert_eq!(m.get(&c), Some(&x));
    kani::cover!(a != b && c == b, "overwrite after removal");
    kani::cover!(a == b && c != a, "slot reused after duplicate");
}

#[kani::proof]
#[kani::unwind(5)]
fn set_retry_then_remove() {
    let [a, b]: [u64; 2] = kani::any();
    let mut s = HashSet::<_, 2>::new();
    assert!(s.insert(a));
    assert_eq!(s.insert(b), a != b);
    assert!(!s.insert(a));
    assert!(s.remove(&a));
    assert!(!s.remove(&a));
    assert_eq!(s.contains(&b), a != b);
    assert!(s.insert(a));
    assert_eq!(s.len(), if a == b { 1 } else { 2 });
    s.clear();
    assert!(s.is_empty());
    kani::cover!(a == b, "retry");
    kani::cover!(a != b, "independent keys");
}
