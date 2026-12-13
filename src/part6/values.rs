use super::collections::{JavserList, JavserMap, JavserObject};

#[derive(Debug, Clone, PartialEq)]
pub enum JavserValue {
    String(String), Int(i64), Float(f64), Bool(bool), Null,
    Array(JavserArray), List(JavserList), Object(JavserObject), Map(JavserMap),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct JavserArray { items: Vec<JavserValue> }

impl JavserArray {
    pub fn new(items: Vec<JavserValue>) -> Self { Self { items } }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn clear(&mut self) { self.items.clear(); }
    pub fn get(&self, index: usize) -> Option<&JavserValue> { self.items.get(index) }
    pub fn get_mut(&mut self, index: usize) -> Option<&mut JavserValue> { self.items.get_mut(index) }
    pub fn set(&mut self, index: usize, value: JavserValue) -> Result<JavserValue, String> {
        let slot = self.items.get_mut(index).ok_or_else(|| format!("Array index {} is out of bounds", index))?;
        Ok(std::mem::replace(slot, value))
    }
    pub fn remove(&mut self, index: usize) -> Result<JavserValue, String> {
        if index >= self.items.len() { return Err(format!("Array index {} is out of bounds", index)); }
        Ok(self.items.remove(index))
    }
    pub fn items(&self) -> &[JavserValue] { &self.items }
}

impl JavserValue {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::String(_) => "string", Self::Int(_) => "int", Self::Float(_) => "float",
            Self::Bool(_) => "bool", Self::Null => "null", Self::Array(_) => "array",
            Self::List(_) => "list", Self::Object(_) => "object", Self::Map(_) => "map",
        }
    }
}
