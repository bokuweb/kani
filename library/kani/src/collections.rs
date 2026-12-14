// Copyright Kani Contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Experimental fixed-capacity models for checking collection behavior without hashing or allocation.
//! Keys must have consistent equality. A new key beyond the bound fails verification.
//!
//! These opt-in types do not replace `std::collections`. The bound counts live keys,
//! not operations. Use [`crate::any`] for an arbitrary initial collection.

use crate::Arbitrary;
use core::borrow::Borrow;
use core::mem;

/// A map with at most `N` distinct keys.
pub struct HashMap<K, V, const N: usize> {
    slots: [Option<(K, V)>; N],
}

impl<K, V, const N: usize> Default for HashMap<K, V, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V, const N: usize> HashMap<K, V, N> {
    const EMPTY: Option<(K, V)> = None;

    pub const fn new() -> Self {
        Self { slots: [Self::EMPTY; N] }
    }

    pub fn len(&self) -> usize {
        let mut len = 0;
        let mut i = 0;
        while i < N {
            len += usize::from(self.slots[i].is_some());
            i += 1;
        }
        len
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }
}

impl<K: Eq, V, const N: usize> HashMap<K, V, N> {
    fn position<Q: Eq + ?Sized>(&self, key: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
    {
        let mut i = 0;
        while i < N {
            if let Some((k, _)) = &self.slots[i]
                && k.borrow() == key
            {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    pub fn contains_key<Q: Eq + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.position(key).is_some()
    }

    pub fn get<Q: Eq + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let i = self.position(key)?;
        Some(&self.slots[i].as_ref()?.1)
    }

    pub fn get_mut<Q: Eq + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let i = self.position(key)?;
        Some(&mut self.slots[i].as_mut()?.1)
    }

    /// Returns the previous value and retains the stored key on replacement.
    ///
    /// # Panics
    ///
    /// Panics if a new key would exceed the bound.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let mut vacant = None;
        let mut i = 0;
        while i < N {
            match &mut self.slots[i] {
                None => vacant = Some(i),
                Some((k, v)) if *k == key => return Some(mem::replace(v, value)),
                Some(_) => {}
            }
            i += 1;
        }
        crate::assert(vacant.is_some(), "collection model capacity exceeded");
        self.slots[vacant.unwrap()] = Some((key, value));
        None
    }

    pub fn remove<Q: Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let i = self.position(key)?;
        Some(self.slots[i].take()?.1)
    }
}

/// A set with at most `N` distinct keys.
pub struct HashSet<K, const N: usize>(HashMap<K, (), N>);

impl<K, const N: usize> Default for HashSet<K, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, const N: usize> HashSet<K, N> {
    pub const fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

impl<K: Eq, const N: usize> HashSet<K, N> {
    pub fn contains<Q: Eq + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.0.contains_key(key)
    }

    /// Returns whether the key was absent.
    ///
    /// # Panics
    ///
    /// Panics if a new key would exceed the bound.
    pub fn insert(&mut self, key: K) -> bool {
        self.0.insert(key, ()).is_none()
    }

    pub fn remove<Q: Eq + ?Sized>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.0.remove(key).is_some()
    }
}

impl<K: Arbitrary + Eq, V: Arbitrary, const N: usize> Arbitrary for HashMap<K, V, N> {
    fn any() -> Self {
        let mut map = Self::new();
        for _ in 0..N {
            if bool::any() {
                map.insert(K::any(), V::any());
            }
        }
        map
    }
}

impl<K: Arbitrary + Eq, const N: usize> Arbitrary for HashSet<K, N> {
    fn any() -> Self {
        Self(HashMap::any())
    }
}

#[cfg(test)]
mod tests;
