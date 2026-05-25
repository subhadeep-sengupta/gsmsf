use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};
use wincode::{SchemaRead, SchemaWrite};

#[derive(
    Debug,
    BorshDeserialize,
    BorshSerialize,
    PartialEq,
    Eq,
    SchemaWrite,
    SchemaRead,
    Serialize,
    Deserialize,
)]
pub struct Person {
    pub age: u8,
    pub name: String,
}
