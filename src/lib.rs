#![deny(missing_docs)]

//! In memory KV storage library

use std::collections::HashMap;

/// Module for parsing client cli args
pub mod cli;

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
    store: HashMap<String, String>,
}

impl KvStore {
    /// # Examples
    /// ```
    /// use crate::kvs::KvStore;
    /// let kv = KvStore::new();
    /// ```
    pub fn new() -> KvStore {
        KvStore {
            store: HashMap::new(),
        }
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
    pub fn get(&self, key: String) -> Option<String> {
        self.store.get(&key).cloned()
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
    pub fn set(&mut self, key: String, val: String) -> Option<String> {
        self.store.insert(key, val)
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
    pub fn remove(&mut self, key: String) -> Option<String> {
        self.store.remove(&key)
    }
}

impl Default for KvStore {
    fn default() -> Self {
        Self::new()
    }
}
