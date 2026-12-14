// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

#[kani::proof]
#[kani::unwind(3)]
fn fresh_key_exceeds_bound() {
    let mut set = kani::collections::HashSet::<_, 1>::new();
    assert!(set.insert(1));
    assert!(!set.insert(1));
    set.insert(2);
}
