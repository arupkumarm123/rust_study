//! Lecture 18 capstone: a hash-chained append-only log.
//!
//! Every entry records the SHA-256 of the entry before it, so changing any
//! past entry breaks every hash after it. Appends are conditional on the
//! caller's view of the head, which turns lost updates into explicit conflicts.

use sha2::{Digest, Sha256};
use std::fmt;

/// Hash of "nothing": the parent of the first entry.
pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Every way a log operation can fail.
#[derive(Debug, PartialEq, Eq)]
pub enum LogError {
    /// The caller's expected head is not the current head.
    Conflict { expected: Head, actual: Head },
    /// A stored entry failed verification.
    Corrupt { index: u64, reason: &'static str },
    /// No entry at this index.
    NotFound(u64),
}

impl fmt::Display for LogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict { expected, actual } => {
                write!(
                    f,
                    "head moved: expected index {}, found {}",
                    expected.index, actual.index
                )
            }
            Self::Corrupt { index, reason } => write!(f, "entry {index} is corrupt: {reason}"),
            Self::NotFound(index) => write!(f, "no entry at index {index}"),
        }
    }
}

impl std::error::Error for LogError {}

/// The position and hash of the newest entry. Index 0 means the log is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    pub index: u64,
    pub hash: String,
}

impl Head {
    pub fn genesis() -> Self {
        Self {
            index: 0,
            hash: GENESIS.to_string(),
        }
    }
}

/// One decoded log entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub index: u64,
    pub prev_hash: String,
    pub payload: String,
}

impl Entry {
    /// Deterministic byte encoding: `index \n prev_hash \n payload`.
    pub fn encode(&self) -> Vec<u8> {
        format!("{}\n{}\n{}", self.index, self.prev_hash, self.payload).into_bytes()
    }

    pub fn decode(index: u64, bytes: &[u8]) -> Result<Self, LogError> {
        let corrupt = |reason| LogError::Corrupt { index, reason };
        let text = std::str::from_utf8(bytes).map_err(|_| corrupt("not UTF-8"))?;
        let mut parts = text.splitn(3, '\n');
        let stored_index = parts.next().and_then(|s| s.parse::<u64>().ok());
        let prev_hash = parts.next().ok_or_else(|| corrupt("missing parent hash"))?;
        let payload = parts.next().ok_or_else(|| corrupt("missing payload"))?;
        if stored_index != Some(index) {
            return Err(corrupt("index mismatch"));
        }
        Ok(Self {
            index,
            prev_hash: prev_hash.to_string(),
            payload: payload.to_string(),
        })
    }
}

/// SHA-256 as lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Storage abstraction: an ordered list of immutable byte blobs.
pub trait Store {
    /// Number of stored blobs.
    fn len(&self) -> u64;
    /// Reads blob number `index`, counting from 1.
    fn read(&self, index: u64) -> Option<&[u8]>;
    /// Appends a blob and returns its index.
    fn push(&mut self, bytes: Vec<u8>) -> u64;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// In-memory store. `blobs` is public so tests can simulate disk corruption.
#[derive(Debug, Default)]
pub struct MemStore {
    pub blobs: Vec<Vec<u8>>,
}

impl Store for MemStore {
    fn len(&self) -> u64 {
        self.blobs.len() as u64
    }
    fn read(&self, index: u64) -> Option<&[u8]> {
        let slot = usize::try_from(index.checked_sub(1)?).ok()?;
        self.blobs.get(slot).map(|b| b.as_slice())
    }
    fn push(&mut self, bytes: Vec<u8>) -> u64 {
        self.blobs.push(bytes);
        self.len()
    }
}

/// The log itself, generic over where the bytes live.
#[derive(Debug, Default)]
pub struct ChainLog<S: Store> {
    store: S,
}

impl<S: Store> ChainLog<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    /// Gives the store back, consuming the log.
    pub fn into_store(self) -> S {
        self.store
    }

    pub fn store_mut(&mut self) -> &mut S {
        &mut self.store
    }

    /// Current head, computed from the newest stored blob.
    pub fn head(&self) -> Head {
        let index = self.store.len();
        match self.store.read(index) {
            Some(bytes) => Head {
                index,
                hash: sha256_hex(bytes),
            },
            None => Head::genesis(),
        }
    }

    /// Appends `payload` only if `expected` is still the head.
    pub fn append(&mut self, expected: &Head, payload: &str) -> Result<Head, LogError> {
        let actual = self.head();
        if *expected != actual {
            return Err(LogError::Conflict {
                expected: expected.clone(),
                actual,
            });
        }
        let entry = Entry {
            index: actual.index + 1,
            prev_hash: actual.hash,
            payload: payload.to_string(),
        };
        let bytes = entry.encode();
        let hash = sha256_hex(&bytes);
        let index = self.store.push(bytes);
        Ok(Head { index, hash })
    }

    pub fn get(&self, index: u64) -> Result<Entry, LogError> {
        let bytes = self.store.read(index).ok_or(LogError::NotFound(index))?;
        Entry::decode(index, bytes)
    }

    /// Walks the whole chain and checks every parent hash. Returns the verified head.
    pub fn verify(&self) -> Result<Head, LogError> {
        let mut head = Head::genesis();
        for index in 1..=self.store.len() {
            let bytes = self.store.read(index).ok_or(LogError::NotFound(index))?;
            let entry = Entry::decode(index, bytes)?;
            if entry.prev_hash != head.hash {
                return Err(LogError::Corrupt {
                    index,
                    reason: "parent hash mismatch",
                });
            }
            head = Head {
                index,
                hash: sha256_hex(bytes),
            };
        }
        Ok(head)
    }

    /// Lazily decodes entries in order. The iterator borrows the log.
    pub fn entries(&self) -> impl Iterator<Item = Result<Entry, LogError>> + '_ {
        (1..=self.store.len()).map(move |index| self.get(index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log_with(payloads: &[&str]) -> ChainLog<MemStore> {
        let mut log = ChainLog::new(MemStore::default());
        for payload in payloads {
            let head = log.head();
            log.append(&head, payload).unwrap();
        }
        log
    }

    #[test]
    fn empty_log_has_genesis_head() {
        let log = ChainLog::new(MemStore::default());
        assert_eq!(log.head(), Head::genesis());
        assert_eq!(log.verify(), Ok(Head::genesis()));
    }

    #[test]
    fn appends_form_a_chain() {
        let log = log_with(&["a", "b", "c"]);
        let entries: Vec<Entry> = log.entries().collect::<Result<_, _>>().unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].prev_hash, GENESIS);
        assert_eq!(entries[1].prev_hash, sha256_hex(&entries[0].encode()));
        assert_eq!(log.verify().unwrap(), log.head());
    }

    #[test]
    fn stale_head_is_a_conflict() {
        let mut log = log_with(&["a"]);
        let stale = Head::genesis();
        let err = log.append(&stale, "b").unwrap_err();
        assert!(matches!(err, LogError::Conflict { ref actual, .. } if actual.index == 1));
        assert_eq!(log.head().index, 1, "a failed append must not write");
    }

    #[test]
    fn same_payloads_give_same_hashes() {
        assert_eq!(log_with(&["x", "y"]).head(), log_with(&["x", "y"]).head());
        assert_ne!(log_with(&["x", "y"]).head(), log_with(&["y", "x"]).head());
    }

    #[test]
    fn tampering_is_detected() {
        let mut log = log_with(&["pay 100", "pay 200", "pay 300"]);
        let forged = Entry {
            index: 2,
            prev_hash: log.get(2).unwrap().prev_hash,
            payload: "pay 999".into(),
        };
        log.store_mut().blobs[1] = forged.encode();
        assert_eq!(
            log.verify(),
            Err(LogError::Corrupt {
                index: 3,
                reason: "parent hash mismatch"
            })
        );
    }

    #[test]
    fn payload_may_contain_newlines() {
        let log = log_with(&["line one\nline two"]);
        assert_eq!(log.get(1).unwrap().payload, "line one\nline two");
        assert_eq!(log.get(2), Err(LogError::NotFound(2)));
    }
}
