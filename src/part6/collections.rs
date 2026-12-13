use std::collections::BTreeMap;
use super::values::JavserValue;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct JavserList { items: Vec<JavserValue> }
impl JavserList {
    pub fn new(items: Vec<JavserValue>) -> Self { Self { items } }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn clear(&mut self) { self.items.clear(); }
    pub fn get(&self, index: usize) -> Option<&JavserValue> { self.items.get(index) }
    pub fn get_mut(&mut self, index: usize) -> Option<&mut JavserValue> { self.items.get_mut(index) }
    pub fn set(&mut self, index: usize, value: JavserValue) -> Result<JavserValue, String> {
        let slot = self.items.get_mut(index).ok_or_else(|| format!("List index {} is out of bounds", index))?;
        Ok(std::mem::replace(slot, value))
    }
    pub fn push(&mut self, value: JavserValue) { self.items.push(value); }
    pub fn insert(&mut self, index: usize, value: JavserValue) -> Result<(), String> {
        if index > self.items.len() { return Err(format!("List index {} is out of bounds", index)); }
        self.items.insert(index, value); Ok(())
    }
    pub fn remove(&mut self, index: usize) -> Result<JavserValue, String> {
        if index >= self.items.len() { return Err(format!("List index {} is out of bounds", index)); }
        Ok(self.items.remove(index))
    }
    pub fn items(&self) -> &[JavserValue] { &self.items }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct JavserMap { entries: BTreeMap<String, JavserValue> }
impl JavserMap {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn clear(&mut self) { self.entries.clear(); }
    pub fn insert(&mut self, key: impl Into<String>, value: JavserValue) -> Option<JavserValue> { self.entries.insert(key.into(), value) }
    pub fn get(&self, key: &str) -> Option<&JavserValue> { self.entries.get(key) }
    pub fn get_mut(&mut self, key: &str) -> Option<&mut JavserValue> { self.entries.get_mut(key) }
    pub fn remove(&mut self, key: &str) -> Option<JavserValue> { self.entries.remove(key) }
    pub fn entries(&self) -> &BTreeMap<String, JavserValue> { &self.entries }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct JavserObject { fields: BTreeMap<String, JavserValue> }
impl JavserObject {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.fields.len() }
    pub fn is_empty(&self) -> bool { self.fields.is_empty() }
    pub fn clear(&mut self) { self.fields.clear(); }
    pub fn set(&mut self, name: impl Into<String>, value: JavserValue) -> Option<JavserValue> { self.fields.insert(name.into(), value) }
    pub fn get(&self, name: &str) -> Option<&JavserValue> { self.fields.get(name) }
    pub fn get_mut(&mut self, name: &str) -> Option<&mut JavserValue> { self.fields.get_mut(name) }
    pub fn remove(&mut self, name: &str) -> Option<JavserValue> { self.fields.remove(name) }
    pub fn fields(&self) -> &BTreeMap<String, JavserValue> { &self.fields }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_mutations_preserve_order() {
        let mut v = JavserList::new(vec![JavserValue::Int(1), JavserValue::Int(3)]);
        v.insert(1, JavserValue::Int(2)).unwrap();
        assert_eq!(v.items(), &[JavserValue::Int(1), JavserValue::Int(2), JavserValue::Int(3)]);
        assert_eq!(v.remove(1).unwrap(), JavserValue::Int(2));
    }
    #[test]
    fn list_rejects_invalid_indexes() {
        let mut v = JavserList::default();
        assert!(v.insert(1, JavserValue::Null).is_err());
        assert!(v.remove(0).is_err());
    }
    #[test]
    fn map_stores_and_removes_keys() {
        let mut v = JavserMap::new();
        v.insert("answer", JavserValue::Int(42));
        assert_eq!(v.get("answer"), Some(&JavserValue::Int(42)));
        assert_eq!(v.remove("answer"), Some(JavserValue::Int(42)));
    }
    #[test]
    fn object_stores_named_fields() {
        let mut v = JavserObject::new();
        v.set("name", JavserValue::String("Javy".into()));
        assert_eq!(v.get("name"), Some(&JavserValue::String("Javy".into())));
    }
}
