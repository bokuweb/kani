// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

extern crate kani;
use kani::collections::{HashMap, HashSet};

fn at_capacity<const N: usize>() {
    let mut stock = HashMap::<u64, u64, N>::new();
    let mut orders = HashSet::<u64, N>::new();
    for key in 0..N as u64 {
        assert_eq!(stock.insert(key, key), None);
        assert!(orders.insert(key));
    }
    let key: u64 = kani::any();
    kani::assume(key < N as u64);
    let value = kani::any();
    assert!(!orders.insert(key));
    assert_eq!(stock.insert(key, value), Some(key));
    assert_eq!(stock.remove(&key), Some(value));
    assert!(orders.remove(&key));
    assert_eq!(stock.insert(N as u64, value), None);
    assert!(orders.insert(N as u64));
    assert_eq!(stock.len(), N);
    assert_eq!(orders.len(), N);
    assert!(!orders.contains(&key));
    assert_eq!(stock.get(&key), None);
    let probe: u64 = kani::any();
    kani::assume(probe <= N as u64 && probe != key);
    assert!(orders.contains(&probe));
    assert_eq!(stock.get(&probe).copied(), Some(if probe == N as u64 { value } else { probe }));
    kani::cover!(key == 0 && probe == N as u64, "replace first");
    kani::cover!(key == N as u64 - 1 && probe == 0, "keep first");
}

#[kani::proof]
#[kani::unwind(18)]
fn full_two() {
    at_capacity::<2>();
}

#[kani::proof]
#[kani::unwind(18)]
fn full_four() {
    at_capacity::<4>();
}

#[kani::proof]
#[kani::unwind(18)]
fn full_eight() {
    at_capacity::<8>();
}

#[kani::proof]
#[kani::unwind(18)]
fn full_sixteen() {
    at_capacity::<16>();
}
