//! Fixed-size ring buffer: pushing into a full ring overwrites the oldest entry. Nothing is
//! allocated after `new`, so a pool of marks never causes per-frame allocation.

/// A ring of at most `capacity` items, oldest first.
#[derive(Clone, Debug)]
pub struct Ring<T> {
    items: Vec<T>,
    capacity: usize,
    next: usize,
}

impl<T> Ring<T> {
    /// A ring that holds up to `capacity` items (at least 1).
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self { items: Vec::with_capacity(capacity), capacity, next: 0 }
    }

    /// Adds `item`; once full, the oldest item is replaced.
    pub fn push(&mut self, item: T) {
        if self.items.len() < self.capacity {
            self.items.push(item);
        } else {
            self.items[self.next] = item;
        }
        self.next = (self.next + 1) % self.capacity;
    }

    /// Number of items held (never more than the capacity).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True when no item is held.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Most items the ring holds.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Every held item, in storage order (not age order).
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    /// Mutable access to every held item.
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.items.iter_mut()
    }

    /// Removes everything.
    pub fn clear(&mut self) {
        self.items.clear();
        self.next = 0;
    }
}
