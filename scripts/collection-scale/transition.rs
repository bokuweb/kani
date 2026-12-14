// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

include!("reserve.rs");

fn agrees(stock: &Stock, orders: &Orders, owners: [Option<u64>; 2]) -> bool {
    let [a, b] = owners;
    if a.is_some() && a == b {
        return false;
    }
    stock.len() == 2
        && stock.get(&false) == Some(&u8::from(a.is_none()))
        && stock.get(&true) == Some(&u8::from(b.is_none()))
        && orders.len() == usize::from(a.is_some()) + usize::from(b.is_some())
        && a.is_none_or(|id| orders.contains(&id))
        && b.is_none_or(|id| orders.contains(&id))
}

#[kani::proof]
#[kani::unwind(4)]
fn one_request() {
    let mut stock: Stock = kani::any();
    let mut orders: Orders = kani::any();
    let mut owners = kani::any();
    kani::assume(agrees(&stock, &orders, owners));

    let (sku, id) = kani::any();
    let actual = reserve(&mut stock, &mut orders, sku, id);
    let duplicate = owners.contains(&Some(id));
    let target = &mut owners[sku as usize];
    let sold_out = target.is_some();
    if duplicate {
        assert_eq!(actual, Outcome::Duplicate);
    } else if sold_out {
        assert_eq!(actual, Outcome::SoldOut);
    } else {
        assert_eq!(actual, Outcome::Accepted);
        *target = Some(id);
    }
    assert!(agrees(&stock, &orders, owners));
    kani::cover!(duplicate && !sold_out, "retry for another available product");
    kani::cover!(duplicate && sold_out, "duplicate takes priority");
    kani::cover!(!duplicate && sold_out, "fresh order rejected");
    kani::cover!(actual == Outcome::Accepted && orders.len() == 1, "first sale");
    kani::cover!(actual == Outcome::Accepted && orders.len() == 2, "last sale");
}

#[kani::proof]
#[kani::unwind(4)]
fn initial_inventory() {
    let mut stock = Stock::new();
    stock.insert(false, 1);
    stock.insert(true, 1);
    assert!(agrees(&stock, &Orders::new(), [None, None]));
}
