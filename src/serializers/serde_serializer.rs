use crate::Serializer;
use serde::{Serialize, de::Deserialize};

pub struct SerdeJSON;

impl<T> Serializer<T> for SerdeJSON
where
    T: Serialize,
    T: for<'de> Deserialize<'de>,
{
    fn to_bytes(&self, value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        serde_json::to_vec(value).map_err(|e| e.into())
    }
    fn from_bytes(&self, bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>> {
        serde_json::from_slice(bytes).map_err(|e| e.into())
    }
}
