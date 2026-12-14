// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

#[cfg(kani)]
extern crate kani;
#[cfg(kani)]
use kani::collections::{HashMap, HashSet};
#[cfg(not(kani))]
use std::collections::{HashMap, HashSet};
#[cfg(kani)]
const CAPACITY: usize = 2;
#[cfg(kani)]
const REQUESTS: usize = 2;

#[cfg(kani)]
type Stock = HashMap<bool, u8, CAPACITY>;
#[cfg(kani)]
type Orders = HashSet<u64, CAPACITY>;
#[cfg(not(kani))]
type Stock = HashMap<bool, u8>;
#[cfg(not(kani))]
type Orders = HashSet<u64>;

#[derive(Debug, PartialEq)]
enum Outcome {
    Accepted,
    Duplicate,
    SoldOut,
}

fn reserve(stock: &mut Stock, orders: &mut Orders, sku: bool, id: u64) -> Outcome {
    if orders.contains(&id) {
        return Outcome::Duplicate;
    }
    let units = stock.get_mut(&sku).unwrap();
    if *units == 0 {
        return Outcome::SoldOut;
    }
    *units -= 1;
    orders.insert(id);
    Outcome::Accepted
}

fn check<const STEPS: usize>(requests: [(bool, u64); STEPS]) {
    let mut stock = Stock::new();
    stock.insert(false, 1);
    stock.insert(true, 1);
    let mut orders = Orders::new();
    let mut owner = [None, None];
    for (sku, id) in requests {
        let outcome = reserve(&mut stock, &mut orders, sku, id);
        let expected = if owner.contains(&Some(id)) {
            Outcome::Duplicate
        } else if owner[sku as usize].is_some() {
            Outcome::SoldOut
        } else {
            owner[sku as usize] = Some(id);
            Outcome::Accepted
        };
        assert_eq!(outcome, expected);
        let mut count = 0;
        for product in [false, true] {
            let buyer = owner[product as usize];
            assert_eq!(stock.get(&product), Some(&u8::from(buyer.is_none())));
            if let Some(accepted) = buyer {
                assert!(orders.contains(&accepted));
                count += 1;
            }
        }
        assert_eq!(orders.len(), count);
        assert_eq!(stock.len(), 2);
        #[cfg(kani)]
        {
            kani::cover!(outcome == Outcome::Duplicate, "duplicate");
            kani::cover!(outcome == Outcome::SoldOut, "sold out");
        }
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(18)]
fn reservations() {
    check::<REQUESTS>(kani::any());
}

#[test]
fn four_requests() {
    for mut code in 0..6usize.pow(4) {
        check::<4>(std::array::from_fn(|_| {
            let request = (code % 2 == 1, (code % 6 / 2) as u64);
            code /= 6;
            request
        }));
    }
}
