use std::collections::HashMap;
use std::sync::Arc;

use uuid::Uuid;

use crate::domains::library::{DocumentPath, SourceId};

/// One version of a file, read with the rights of one person.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TextKey {
    pub user_id: Uuid,
    pub source: SourceId,
    pub path: DocumentPath,
    pub revision: String,
}

/// The texts that were read last, up to a number of bytes.
pub struct TextCache {
    texts: HashMap<TextKey, (u64, Arc<str>)>,
    clock: u64,
    size: usize,
    max_size: usize,
}

impl TextCache {
    pub fn new(max_size: usize) -> Self {
        Self {
            texts: HashMap::new(),
            clock: 0,
            size: 0,
            max_size,
        }
    }

    pub fn get(&mut self, key: &TextKey) -> Option<Arc<str>> {
        self.clock += 1;
        let (used, text) = self.texts.get_mut(key)?;
        *used = self.clock;
        Some(Arc::clone(text))
    }

    pub fn insert(&mut self, key: TextKey, text: Arc<str>) {
        self.clock += 1;
        self.size += weight(&key, &text);
        if let Some((_, before)) = self.texts.insert(key.clone(), (self.clock, text)) {
            self.size -= weight(&key, &before);
        }
        while self.size > self.max_size {
            let oldest = self.texts.iter().min_by_key(|(_, (used, _))| *used);
            let Some(key) = oldest.map(|(key, _)| key.clone()) else {
                return;
            };
            if let Some((_, text)) = self.texts.remove(&key) {
                self.size -= weight(&key, &text);
            }
        }
    }
}

/// Files without text take room too.
fn weight(key: &TextKey, text: &str) -> usize {
    text.len() + key.path.as_str().len() + key.revision.len() + 128
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgets_what_was_not_used_for_longest() {
        let key = |path: &str| TextKey {
            user_id: Uuid::nil(),
            source: SourceId::my_files(),
            path: DocumentPath::parse(path).expect("path"),
            revision: "1".to_owned(),
        };
        let text: Arc<str> = "a".repeat(300).into();
        let mut cache = TextCache::new(1000);
        cache.insert(key("a"), Arc::clone(&text));
        cache.insert(key("b"), Arc::clone(&text));
        assert!(cache.get(&key("a")).is_some());
        cache.insert(key("c"), Arc::clone(&text));
        assert!(cache.get(&key("b")).is_none());
        assert!(cache.get(&key("a")).is_some() && cache.get(&key("c")).is_some());
        cache.insert(key("d"), "a".repeat(2000).into());
        assert_eq!(cache.size, 0);
    }
}
