pub mod serializers;
pub use serializers::*;

pub mod data;
pub use data::*;

pub mod storage;
pub use storage::*;

pub trait Serializer<T> {
    fn to_bytes(&self, value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>>;
    fn from_bytes(&self, bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>>;
}
