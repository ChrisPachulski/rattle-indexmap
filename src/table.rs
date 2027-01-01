//! The hash table: which entry of the list has a given key.
//!
//! Open addressing with linear probing. A slot holds the position of an entry in the map's list and
//! the top of its key's hash, or `EMPTY`. A lookup then passes over the slots of other keys without
//! going to their entries. Removing closes the gap behind it, so there are no tombstones.

/// How many low bits of a slot are the position. An entry is at least eight bytes long, so a list
/// that needs more bits does not fit in an address space of 2^48 bytes.
const POSITION_BITS: u32 = 48;
/// No slot of an entry: its position would be too large.
const EMPTY: u64 = u64::MAX;
const SMALLEST: usize = 8;

fn slot_for(hash: u64, position: usize) -> u64 {
    hash >> POSITION_BITS << POSITION_BITS | position as u64
}

fn position_in(slot: u64) -> usize {
    (slot & ((1 << POSITION_BITS) - 1)) as usize
}

#[derive(Clone)]
pub(crate) struct Table {
    /// A power of two long, or empty. At most three quarters are in use.
    slots: Vec<u64>,
}

impl Table {
    pub(crate) fn new() -> Table {
        Table { slots: Vec::new() }
    }

    /// The first slot to look at for `hash`. The table must have slots.
    fn home(&self, hash: u64) -> usize {
        (hash as usize) & (self.slots.len() - 1)
    }

    fn after(&self, slot: usize) -> usize {
        (slot + 1) & (self.slots.len() - 1)
    }

    /// The position for which `is_match` holds, among those that share `hash`'s run of slots.
    pub(crate) fn find<F: Fn(usize) -> bool>(&self, hash: u64, is_match: F) -> Option<usize> {
        if self.slots.is_empty() {
            return None;
        }
        let mut at = self.home(hash);
        loop {
            let slot = self.slots[at];
            if slot == EMPTY {
                return None;
            }
            if (slot ^ hash) >> POSITION_BITS == 0 && is_match(position_in(slot)) {
                return Some(position_in(slot));
            }
            at = self.after(at);
        }
    }

    /// Adds `position`, which no slot holds yet. There must be room for it.
    pub(crate) fn insert(&mut self, hash: u64, position: usize) {
        let mut slot = self.home(hash);
        while self.slots[slot] != EMPTY {
            slot = self.after(slot);
        }
        self.slots[slot] = slot_for(hash, position);
    }

    /// True if `count` entries need a larger table.
    pub(crate) fn is_full_at(&self, count: usize) -> bool {
        count > self.slots.len() / 4 * 3
    }

    /// Empties the table and gives it room for `count` entries.
    pub(crate) fn reset(&mut self, count: usize) {
        let mut size = SMALLEST;
        while count > size / 4 * 3 {
            size *= 2;
        }
        if size == self.slots.len() {
            for slot in self.slots.iter_mut() {
                *slot = EMPTY;
            }
        } else {
            self.slots = vec![EMPTY; size];
        }
    }

    /// The slot that holds `position`, whose key has `hash`.
    fn slot_of(&self, hash: u64, position: usize) -> usize {
        let held = slot_for(hash, position);
        let mut at = self.home(hash);
        while self.slots[at] != held {
            at = self.after(at);
        }
        at
    }

    /// Makes the slot that holds `old` hold `new`.
    pub(crate) fn move_position(&mut self, hash: u64, old: usize, new: usize) {
        let slot = self.slot_of(hash, old);
        self.slots[slot] = slot_for(hash, new);
    }

    /// Lowers by one every position after `removed`, by going over the whole table.
    ///
    /// Without a branch, so that several slots are done at once. The shift leaves only the position,
    /// at the top, where the difference is negative for one after `removed`. For `EMPTY` it is not.
    pub(crate) fn close_positions(&mut self, removed: usize) {
        let shift = u64::BITS - POSITION_BITS;
        let removed = (removed as u64) << shift;
        for slot in self.slots.iter_mut() {
            let is_after = removed.wrapping_sub(*slot << shift) >> (u64::BITS - 1);
            *slot = slot.wrapping_sub(is_after);
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.slots.len()
    }

    /// Removes `position`. `hash_at` gives the hash of the key at a position that is still held.
    pub(crate) fn remove<F: Fn(usize) -> u64>(&mut self, hash: u64, position: usize, hash_at: F) {
        let mask = self.slots.len() - 1;
        let mut gap = self.slot_of(hash, position);
        let mut slot = self.after(gap);
        while self.slots[slot] != EMPTY {
            // An entry can fill the gap unless its home lies after the gap.
            let home = self.home(hash_at(position_in(self.slots[slot])));
            let from_home = slot.wrapping_sub(home) & mask;
            let from_gap = slot.wrapping_sub(gap) & mask;
            if from_home >= from_gap {
                self.slots[gap] = self.slots[slot];
                gap = slot;
            }
            slot = self.after(slot);
        }
        self.slots[gap] = EMPTY;
    }
}
