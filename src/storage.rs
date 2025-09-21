use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct Storage {
    pub inner: Arc<Mutex<HashMap<String, String>>>,
}

impl Storage {
    pub fn new() -> Self {
        Storage {
            inner: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn set(&self, key: String, val: String) {
        let mut map = self.inner.lock().unwrap();
        map.insert(key, val);
    }

    pub fn get(&self, key: String) -> Option<String> {
        let map = self.inner.lock().unwrap();
        map.get(&key).cloned()
    }

    pub fn del(&self, key: String) -> bool {
        let mut map = self.inner.lock().unwrap();
        map.remove(&key).is_some()
    }

    pub fn snapshot(&self) -> HashMap<String, String> {
        let map = self.inner.lock().unwrap();
        map.clone()
    }
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn test_storage() {
        let storage = Storage::new();
        storage.set("key".to_string(), "value".to_string());
        assert_eq!(storage.get("key".to_string()), Some("value".to_string()));
        assert!(storage.del("key".to_string()));
        assert_eq!(storage.get("key".to_string()), None);
        assert_eq!(storage.snapshot(), HashMap::new());
    }
}
