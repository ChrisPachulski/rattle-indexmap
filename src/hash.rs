//! The hash of a key: SipHash-1-3 with random keys, as the standard library's `RandomState` has.
//!
//! It is written out here so that text, the usual key, is hashed in one go. The standard library's
//! hasher is given the text and then a byte that ends it, and has to be ready for more after each.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash, Hasher};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

/// What `str` adds after its bytes, so that `("ab", "c")` and `("a", "bc")` differ.
const END_OF_TEXT: u64 = 0xff;

/// The secret keys of one map.
#[derive(Clone, Copy)]
pub struct Keys {
    first: u64,
    second: u64,
}

impl Keys {
    /// Random for the process, and different for each map.
    pub(crate) fn new() -> Keys {
        static RANDOM: OnceLock<(u64, u64)> = OnceLock::new();
        static MAPS: AtomicU64 = AtomicU64::new(0);
        let (first, second) = *RANDOM.get_or_init(|| {
            let random = RandomState::new();
            (random.hash_one(0u64), random.hash_one(1u64))
        });
        Keys {
            first: first.wrapping_add(MAPS.fetch_add(1, Ordering::Relaxed)),
            second,
        }
    }

    pub(crate) fn hash<T: Hash>(&self, value: &T) -> u64 {
        let mut hasher = SipHasher {
            state: State::new(self),
            tail: 0,
            length: 0,
        };
        value.hash(&mut hasher);
        hasher.finish()
    }

    /// What `hash` gives for the text.
    pub(crate) fn hash_text(&self, text: &str) -> u64 {
        let bytes = text.as_bytes();
        let mut state = State::new(self);
        let mut at = 0;
        while bytes.len() - at >= 8 {
            state.take(word_at(bytes, at));
            at += 8;
        }
        let left = bytes.len() - at;
        let tail = if left == 0 {
            0
        } else if at > 0 {
            word_at(bytes, bytes.len() - 8) >> (64 - 8 * left)
        } else {
            short_word(bytes)
        };
        state.take_end(tail | END_OF_TEXT << (8 * left), left == 7, bytes.len() + 1)
    }
}

/// The eight bytes from `at`, the first of them lowest.
#[inline]
fn word_at(bytes: &[u8], at: usize) -> u64 {
    let mut word = [0; 8];
    word.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(word)
}

/// Fewer than eight bytes, the first of them lowest.
#[inline]
fn short_word(bytes: &[u8]) -> u64 {
    let mut word = 0;
    for byte in bytes.iter().rev() {
        word = word << 8 | *byte as u64;
    }
    word
}

struct State {
    v0: u64,
    v1: u64,
    v2: u64,
    v3: u64,
}

impl State {
    #[inline]
    fn new(keys: &Keys) -> State {
        State {
            v0: keys.first ^ 0x736f_6d65_7073_6575,
            v1: keys.second ^ 0x646f_7261_6e64_6f6d,
            v2: keys.first ^ 0x6c79_6765_6e65_7261,
            v3: keys.second ^ 0x7465_6462_7974_6573,
        }
    }

    #[inline]
    fn round(&mut self) {
        let v0 = self.v0.wrapping_add(self.v1);
        let v2 = self.v2.wrapping_add(self.v3);
        let v1 = self.v1.rotate_left(13) ^ v0;
        let v3 = self.v3.rotate_left(16) ^ v2;
        let v2 = v2.wrapping_add(v1);
        let v0 = v0.rotate_left(32).wrapping_add(v3);
        self.v0 = v0;
        self.v1 = v1.rotate_left(17) ^ v2;
        self.v2 = v2.rotate_left(32);
        self.v3 = v3.rotate_left(21) ^ v0;
    }

    #[inline]
    fn take(&mut self, word: u64) {
        self.v3 ^= word;
        self.round();
        self.v0 ^= word;
    }

    /// The hash, after a last word of `length % 8` bytes. `tail` is a whole word before that one if
    /// `is_whole`.
    #[inline]
    fn take_end(&mut self, tail: u64, is_whole: bool, length: usize) -> u64 {
        let mut last = tail;
        if is_whole {
            self.take(tail);
            last = 0;
        }
        self.take(last | (length as u64) << 56);
        self.v2 ^= 0xff;
        self.round();
        self.round();
        self.round();
        self.v0 ^ self.v1 ^ self.v2 ^ self.v3
    }
}

/// For keys of any type.
struct SipHasher {
    state: State,
    /// The bytes after the last whole word, the first of them lowest.
    tail: u64,
    length: usize,
}

impl Hasher for SipHasher {
    fn write(&mut self, bytes: &[u8]) {
        let held = self.length % 8;
        self.length = self.length.wrapping_add(bytes.len());
        let mut at = 0;
        if held > 0 {
            let room = 8 - held;
            if bytes.len() < room {
                self.tail |= short_word(bytes) << (8 * held);
                return;
            }
            self.state
                .take(self.tail | short_word(&bytes[..room]) << (8 * held));
            at = room;
        }
        while bytes.len() - at >= 8 {
            self.state.take(word_at(bytes, at));
            at += 8;
        }
        self.tail = short_word(&bytes[at..]);
    }

    fn finish(&self) -> u64 {
        let mut state = State { ..self.state };
        state.take_end(self.tail, false, self.length)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    use super::Keys;

    /// `DefaultHasher::new()` is SipHash-1-3 with keys of 0.
    fn expected<T: Hash>(value: &T) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    const ZERO: Keys = Keys {
        first: 0,
        second: 0,
    };

    #[test]
    fn hashes_as_the_standard_library_does() {
        let mut text = String::new();
        for i in 0..70u8 {
            assert_eq!(ZERO.hash_text(text.as_str()), expected(&text), "{}", text);
            assert_eq!(ZERO.hash(&text), expected(&text), "{}", text);
            let parts = (i, text.as_str(), i as u16, text.as_str(), i as u64 * 7919);
            assert_eq!(ZERO.hash(&parts), expected(&parts), "{}", text);
            text.push((b'!' + i) as char);
        }
        assert_eq!(ZERO.hash(&()), expected(&()));
    }

    #[test]
    fn each_map_has_its_own_keys() {
        assert_ne!(Keys::new().hash_text("a"), Keys::new().hash_text("a"));
    }
}
