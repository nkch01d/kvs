//! Kv store backend

use std::io::BufWriter;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs::File, io, path::Path};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error enum that represents all possible errors in KvStore
///
/// For now I have super vague understanding about "proper" error handling in Rust
/// Will be improved in the future
#[derive(Error, Debug)]
pub enum KvError {
    /// An error returned from [`KvStore::open()`]
    #[error("Failed to open KvStore")]
    OpenError(#[from] io::Error),

    /// An error returned from [`KvStore::get()`]
    #[error("Failed to retrieve data")]
    GetError,

    /// An error returned from [`KvStore::set()`]
    #[error("Failed to set data")]
    SetError,

    /// An error returned from [`KvStore::remove()`]
    #[error("Failed to remove data")]
    RemoveError,
}

/// Result type returned from all methods of [`KvStore`]
pub type Result<T> = std::result::Result<T, KvError>;

fn get_timestamp_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime went backwards")
        .as_millis()
}

#[derive(Debug, Serialize, Deserialize)]
struct LogEntry {
    crc: u64,
    timestamp: u128,
    key_size: u64,
    value_size: u64,
    key: &[u8],
    value: &[u8],
}

impl LogEntry {
    pub fn new(key: &[u8], value: &[u8]) {
        LogEntry {
            crc: 0,
            timestamp: get_timestamp_ms(),
            key_size: key.len(),
            value_size: val.len(),
            key,
            value,
        }
    }
}

type IndexKey = String;
struct IndexValue {
    value_size: u64,
    value_pos: u64,
    timestamp: u128,
    file_id: File,
}

/// In memory KV storage that uses the [`std::collections::HashMap`] internally
///
/// # Examples
///
/// ```
/// use crate::kvs::KvStore;
///
/// let mut kv = KvStore::new();
/// let (key, val) = (String::from("a"), String::from("b"));
///
/// kv.set(key.clone(), val);
/// kv.get(key.clone());
/// kv.remove(key);
/// ```
pub struct KvStore {
    store: HashMap<IndexKey, IndexValue>,
    buff_writer: BufWriter<File>,
    current_log_file: File,
}

impl KvStore {
    /// Creates KvStore by opening existing log file
    pub fn open(_path: &Path) -> Result<KvStore> {
        unimplemented!();
    }

    /// # Examples
    /// ```
    /// use crate::kvs::KvStore;
    /// let kv = KvStore::new();
    /// ```
    fn new() -> KvStore {
        KvStore {}
    }

    /// Returns a copy of the value corresponding to the key
    ///
    /// # Examples
    /// ```
    /// use crate::kvs::KvStore;
    /// let mut kv = KvStore::new();
    /// let (key, val) = (String::from("a"), String::from("b"));
    /// kv.set(key.clone(), val.clone());
    /// assert_eq!(kv.get(key), Some(val));
    /// assert_eq!(kv.get("chivauva".to_string()), None);
    /// ```
    pub fn get(&self, key: String) -> Result<Option<String>> {
        unimplemented!();
    }

    /// Inserts a key-value pair into the storage
    /// If storage didn't have this key present, [`None`] is returned.
    ///
    /// If the storage did have this key present, the value is updated and the old
    /// value is returned.
    ///
    /// # Examples
    ///
    /// ```
    /// use crate::kvs::KvStore;
    ///
    /// let mut kv = KvStore::new();
    /// let (key, val) = (String::from("c"), String::from("b"));
    /// assert_eq!(kv.set(key.clone(), val.clone()), None);
    /// assert_eq!(kv.set(key, "ww".to_string()), Some(val));
    /// ```
    pub fn set(&mut self, key: String, val: String) -> Result<()> {
        unimplemented!();
    }

    /// Removes a key-value pair from the storage
    ///
    /// If storage didn't have this key present, [`None`] is returned.
    ///
    /// If the storage did have this key present, the key-value pair is removed and
    /// the removed value is returned.
    ///
    /// # Examples
    ///
    /// ```
    /// use crate::kvs::KvStore;
    /// let mut kv = KvStore::new();
    /// let (key, val) = (String::from("c"), String::from("b"));
    /// assert_eq!(kv.remove("chivauva".to_string()), None);
    /// assert_eq!(kv.set(key.clone(), val.clone()), None);
    /// assert_eq!(kv.remove(key), Some(val));
    /// ```
    pub fn remove(&mut self, key: String) -> Result<()> {
        unimplemented!();
    }
}

impl Default for KvStore {
    fn default() -> Self {
        Self::new()
    }
}
