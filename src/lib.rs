use std::collections::HashMap;

pub mod cli;

pub struct KvStore {
    store: HashMap<String, String>,
}

impl KvStore {
    pub fn new() -> KvStore {
        KvStore {
            store: HashMap::new(),
        }
    }

    pub fn get(&self, key: String) -> Option<String> {
        self.store.get(&key).cloned()
    }

    pub fn set(&mut self, key: String, val: String) -> Option<String> {
        self.store.insert(key, val)
    }

    pub fn remove(&mut self, key: String) -> Option<String> {
        self.store.remove(&key)
    }
}
