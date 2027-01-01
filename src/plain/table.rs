//! Which entry of the list has a given key. This is `../table.rt` without its contracts, for cargo. `oracle/tests/twin.rs` compares the two.
//!
//! The positions of the keys whose hashes share their low bits form a chain, from the last one down. `heads` has where each
//! chain starts, and each position's node has the next one. A link also has the top half of the hash of the key that it
//! leads to, so that a lookup passes over most other keys without going to their entries.

/// One more than this can't be said in a link. It is far more than fit in the memory of most machines.
const MOST: usize = u32::MAX as usize;

const SMALLEST: usize = 8;

#[derive(Clone, Copy)]
pub(crate) struct Link {
    /// The top half of the hash there.
    tag: u32,
    /// One more than the position, or 0 at the end of a chain.
    end: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct Node {
    hash: u64,
    next: Link,
}

#[derive(Clone)]
pub(crate) struct Table {
    heads: Vec<Link>,
    nodes: Vec<Node>,
}

#[inline]
fn home_of(hash: u64, count: usize) -> usize {
    hash as usize & (count - 1)
}

#[inline]
fn tag_of(hash: u64) -> u32 {
    (hash >> 32) as u32
}

#[inline]
fn link_to(hash: u64, position: usize) -> Link {
    Link { tag: tag_of(hash), end: position as u32 + 1 }
}

/// The same link after `removed` has left the list.
#[inline]
fn lower(link: Link, removed: usize) -> Link {
    if link.end as usize > removed + 1 { Link { tag: link.tag, end: link.end - 1 } } else { link }
}

impl Table {
    pub(crate) fn new() -> Table {
        Table { heads: Vec::new(), nodes: Vec::new() }
    }

    #[inline]
    pub(crate) fn hash_at(&self, position: usize) -> u64 {
        self.nodes[position].hash
    }

    /// Where a chain starts.
    #[inline]
    fn head(&self, chain: usize) -> Link {
        self.heads[chain]
    }

    #[inline]
    fn set_head(&mut self, chain: usize, link: Link) {
        self.heads[chain] = link;
    }

    /// Where a position's chain goes on.
    #[inline]
    fn next(&self, position: usize) -> Link {
        self.nodes[position].next
    }

    #[inline]
    fn set_next(&mut self, position: usize, link: Link) {
        self.nodes[position].next = link;
    }

    /// A position with this hash for which `is_match` holds.
    #[inline]
    pub(crate) fn find<F: Fn(usize) -> bool>(&self, hash: u64, is_match: F) -> Option<usize> {
        if self.heads.is_empty() {
            return None;
        }
        let tag = tag_of(hash);
        let mut link = self.head(home_of(hash, self.heads.len()));
        while link.end != 0 {
            let position = link.end as usize - 1;
            if link.tag == tag && is_match(position) {
                return Some(position);
            }
            link = self.next(position);
        }
        None
    }

    /// Adds a position at the end.
    #[inline]
    pub(crate) fn push(&mut self, hash: u64) {
        let position = self.nodes.len();
        if position >= MOST {
            panic!("too many entries");
        }
        if position >= self.heads.len() / 4 * 3 {
            self.rebuild((self.heads.len() * 2).max(SMALLEST));
        }
        let chain = home_of(hash, self.heads.len());
        let next = self.head(chain);
        self.nodes.push(Node { hash, next });
        self.set_head(chain, link_to(hash, position));
    }

    /// Makes all chains again, `size` of them.
    fn rebuild(&mut self, size: usize) {
        self.heads = vec![Link { tag: 0, end: 0 }; size];
        let mut position = 0;
        while position < self.nodes.len() {
            let hash = self.hash_at(position);
            let chain = home_of(hash, self.heads.len());
            let next = self.head(chain);
            self.set_next(position, next);
            self.set_head(chain, link_to(hash, position));
            position += 1;
        }
    }

    /// Takes a position out of its chain.
    fn unlink(&mut self, position: usize) {
        let next = self.next(position);
        let chain = home_of(self.hash_at(position), self.heads.len());
        let mut link = self.head(chain);
        if link.end as usize == position + 1 {
            self.set_head(chain, next);
            return;
        }
        loop {
            let at = link.end as usize - 1;
            link = self.next(at);
            if link.end as usize == position + 1 {
                self.set_next(at, next);
                return;
            }
        }
    }

    /// Puts a position into the chain of its hash.
    fn relink(&mut self, position: usize) {
        let hash = self.hash_at(position);
        let chain = home_of(hash, self.heads.len());
        let mut link = self.head(chain);
        if link.end as usize <= position {
            self.set_next(position, link);
            self.set_head(chain, link_to(hash, position));
            return;
        }
        loop {
            let at = link.end as usize - 1;
            link = self.next(at);
            if link.end as usize <= position {
                self.set_next(position, link);
                self.set_next(at, link_to(hash, position));
                return;
            }
        }
    }

    /// Takes the last position off, and gives its hash.
    pub(crate) fn pop(&mut self) -> u64 {
        let last = self.nodes.len() - 1;
        self.unlink(last);
        let hash = self.hash_at(last);
        self.nodes.truncate(last);
        hash
    }

    /// Takes a position out, and puts the last one in its place.
    pub(crate) fn remove_swapping(&mut self, position: usize) {
        let hash = self.pop();
        if position < self.nodes.len() {
            self.unlink(position);
            self.nodes[position].hash = hash;
            self.relink(position);
        }
    }

    /// Takes a position out, and moves all after it up by one.
    pub(crate) fn remove_shifting(&mut self, position: usize) {
        self.unlink(position);
        // Going over all heads costs less than finding those of many positions.
        if self.nodes.len() - position > self.heads.len() / 4 {
            self.lower_all_heads(position);
        } else {
            self.lower_heads(position);
        }
        self.nodes.remove(position);
        let mut at = position;
        while at < self.nodes.len() {
            let next = self.next(at);
            self.set_next(at, lower(next, position));
            at += 1;
        }
    }

    fn lower_all_heads(&mut self, removed: usize) {
        let mut chain = 0;
        while chain < self.heads.len() {
            self.heads[chain] = lower(self.heads[chain], removed);
            chain += 1;
        }
    }

    /// The same, by way of the positions after `removed`.
    fn lower_heads(&mut self, removed: usize) {
        let mut at = removed + 1;
        while at < self.nodes.len() {
            let chain = home_of(self.hash_at(at), self.heads.len());
            let link = self.head(chain);
            if link.end as usize == at + 1 {
                self.set_head(chain, lower(link, removed));
            }
            at += 1;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.heads = Vec::new();
        self.nodes.clear();
    }

    /// Makes room for so many more positions.
    pub(crate) fn reserve(&mut self, more: usize) {
        let count = self.nodes.len().saturating_add(more).min(MOST);
        self.nodes.reserve(count - self.nodes.len());
        let mut size = self.heads.len().max(SMALLEST);
        while count > size / 4 * 3 {
            size *= 2;
        }
        if size > self.heads.len() {
            self.rebuild(size);
        }
    }
}
