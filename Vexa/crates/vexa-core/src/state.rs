use std::any::Any;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StateKey(pub u64);

impl StateKey
{
    pub const fn new(value: u64) -> Self
    {
        Self(value)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(value: &str) -> Self
    {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in value.as_bytes()
        {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        Self(hash)
    }

    pub fn combine(self, other: StateKey) -> Self
    {
        Self(self.0 ^ other.0.rotate_left(13))
    }
}

pub struct StateStore
{
    states: HashMap<StateKey, Box<dyn Any>>,
}

impl StateStore
{
    pub fn new() -> Self
    {
        Self {
            states: HashMap::new(),
        }
    }

    pub fn get<T: Any>(&self, key: StateKey) -> Option<&T>
    {
        self.states.get(&key)?.downcast_ref()
    }

    pub fn get_mut<T: Any>(&mut self, key: StateKey) -> Option<&mut T>
    {
        self.states.get_mut(&key)?.downcast_mut()
    }

    pub fn get_or_insert_with<T: Any>(&mut self, key: StateKey, create: impl FnOnce() -> T) -> &mut T
    {
        self.states
            .entry(key)
            .or_insert_with(|| Box::new(create()))
            .downcast_mut()
            .expect("state type mismatch")
    }

    pub fn insert<T: Any>(&mut self, key: StateKey, value: T)
    {
        self.states.insert(key, Box::new(value));
    }

    pub fn remove(&mut self, key: StateKey) -> bool
    {
        self.states.remove(&key).is_some()
    }

    pub fn clear(&mut self)
    {
        self.states.clear();
    }

    pub fn len(&self) -> usize
    {
        self.states.len()
    }

    pub fn is_empty(&self) -> bool
    {
        self.states.is_empty()
    }
}

impl Default for StateStore
{
    fn default() -> Self
    {
        Self::new()
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn string_keys_are_stable()
    {
        assert_eq!(StateKey::from_str("scroll.main"), StateKey::from_str("scroll.main"));
        assert_ne!(StateKey::from_str("scroll.main"), StateKey::from_str("scroll.side"));
    }

    #[test]
    fn typed_state_round_trip()
    {
        let mut store = StateStore::new();
        let key = StateKey::from_str("input.name");
        store.insert(key, String::from("Mizuki"));
        assert_eq!(store.get::<String>(key).map(String::as_str), Some("Mizuki"));
        store.get_mut::<String>(key).unwrap().push('!');
        assert_eq!(store.get::<String>(key).map(String::as_str), Some("Mizuki!"));
        assert!(store.remove(key));
        assert!(store.get::<String>(key).is_none());
    }

    #[test]
    fn get_or_insert_creates_once()
    {
        let mut store = StateStore::new();
        let key = StateKey::new(7);
        let value = store.get_or_insert_with(key, || 42u32);
        *value += 1;
        let value = store.get_or_insert_with(key, || 0u32);
        assert_eq!(*value, 43);
    }
}