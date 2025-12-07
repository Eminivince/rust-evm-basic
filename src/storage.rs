use std::collections::HashMap;
use ethnum::U256;

pub struct Storage {
    pub data: HashMap<U256, U256>,
    pub cache: HashMap<U256, U256>,
}

impl Storage {
    pub fn new() -> Self {
        Storage {
            data: HashMap::new(),
            cache: HashMap::new(),
        }
    }

    pub fn store(&mut self, key: U256, value: U256) {
        self.data.insert(key, value);
    }

    pub fn load(&mut self, key: U256) -> (bool, &U256) {
        let cache_size = 1024;
        let is_warm = self.cache.contains_key(&key);
        let is_contained = self.data.contains_key(&key);

        if !is_contained {
            return (is_warm, &U256::ZERO);
        }
        if !is_warm {
            // Mark as warm by adding to cache
            if self.cache.len() >= cache_size {
                // Simple eviction policy: remove a random key (not optimal, just for demonstration)
                if let Some(first_key) = self.cache.keys().next().cloned() {
                    self.cache.remove(&first_key);
                }
            }
            self.cache
                .insert(key, self.data.get(&key).cloned().unwrap());
            (is_warm, self.data.get(&key).unwrap())
        } else {
            (is_warm, self.data.get(&key).unwrap())
        }
    }
}
