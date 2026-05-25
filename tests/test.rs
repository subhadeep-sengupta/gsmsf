use gsmsf::{Borsh, Person, SerdeJSON, Storage, Wincode};

#[test]
fn test_borsh() {
    let person = Person {
        name: "Subhadeep".to_string(),
        age: 24,
    };

    let mut storage = Storage::new(Borsh);
    assert!(!storage.has_data());
    storage.save(&person).unwrap();
    assert_eq!(storage.load().unwrap(), person)
}

#[test]
fn test_wincode() {
    let person = Person {
        age: 24,
        name: "Subhadeep".to_string(),
    };

    let mut storage = Storage::new(Wincode);
    assert!(!storage.has_data());
    storage.save(&person).unwrap();
    assert_eq!(storage.load().unwrap(), person);
}

#[test]
fn test_serde() {
    let person = Person {
        name: "Subhadeep".to_string(),
        age: 24,
    };

    let mut storage = Storage::new(SerdeJSON);
    assert!(!storage.has_data());
    storage.save(&person).unwrap();
    assert_eq!(storage.load().unwrap(), person);
}
