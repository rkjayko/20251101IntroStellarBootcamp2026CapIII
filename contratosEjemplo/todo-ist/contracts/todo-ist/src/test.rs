#![cfg(test)]

use super::*;
use soroban_sdk::{Env, String};

#[test]
fn test_create_and_get_book() {
    let env = Env::default();
    let contract_id = env.register(BookContract, ());
    let client = BookContractClient::new(&env, &contract_id);

    let title = String::from_str(&env, "The Rust Programming Language");
    let author = String::from_str(&env, "Steve Klabnik");

    let book = client.create_book(&title, &author);
    
    assert_eq!(book.id, 1);
    assert_eq!(book.title, title);
    assert_eq!(book.author, author);

    let retrieved_book = client.get_book(&1);
    assert!(retrieved_book.is_some());
    
    let retrieved = retrieved_book.unwrap();
    assert_eq!(retrieved.id, 1);
    assert_eq!(retrieved.title, title);
    assert_eq!(retrieved.author, author);
}

#[test]
fn test_create_multiple_books() {
    let env = Env::default();
    let contract_id = env.register(BookContract, ());
    let client = BookContractClient::new(&env, &contract_id);

    let book1 = client.create_book(
        &String::from_str(&env, "Book 1"),
        &String::from_str(&env, "Author 1")
    );
    assert_eq!(book1.id, 1);

    let book2 = client.create_book(
        &String::from_str(&env, "Book 2"),
        &String::from_str(&env, "Author 2")
    );
    assert_eq!(book2.id, 2);

    let total = client.get_total_books();
    assert_eq!(total, 2);
}

#[test]
fn test_update_book() {
    let env = Env::default();
    let contract_id = env.register(BookContract, ());
    let client = BookContractClient::new(&env, &contract_id);

    let book = client.create_book(
        &String::from_str(&env, "Original Title"),
        &String::from_str(&env, "Original Author")
    );

    let new_title = String::from_str(&env, "Updated Title");
    let new_author = String::from_str(&env, "Updated Author");
    
    let updated = client.update_book(&book.id, &new_title, &new_author);
    assert!(updated.is_some());
    
    let updated_book = updated.unwrap();
    assert_eq!(updated_book.title, new_title);
    assert_eq!(updated_book.author, new_author);

    let retrieved = client.get_book(&book.id).unwrap();
    assert_eq!(retrieved.title, new_title);
    assert_eq!(retrieved.author, new_author);
}

#[test]
fn test_update_nonexistent_book() {
    let env = Env::default();
    let contract_id = env.register(BookContract, ());
    let client = BookContractClient::new(&env, &contract_id);

    let result = client.update_book(
        &999,
        &String::from_str(&env, "Title"),
        &String::from_str(&env, "Author")
    );
    
    assert!(result.is_none());
}

#[test]
fn test_delete_book() {
    let env = Env::default();
    let contract_id = env.register(BookContract, ());
    let client = BookContractClient::new(&env, &contract_id);

    let book = client.create_book(
        &String::from_str(&env, "Book to Delete"),
        &String::from_str(&env, "Author")
    );

    // Verificar que existe
    assert!(client.get_book(&book.id).is_some());

    // Eliminar libro
    let deleted = client.delete_book(&book.id);
    assert!(deleted);

    // Verificar que ya no existe
    assert!(client.get_book(&book.id).is_none());
}

#[test]
fn test_delete_nonexistent_book() {
    let env = Env::default();
    let contract_id = env.register(BookContract, ());
    let client = BookContractClient::new(&env, &contract_id);

    let result = client.delete_book(&999);
    assert!(!result);
}

#[test]
fn test_get_nonexistent_book() {
    let env = Env::default();
    let contract_id = env.register(BookContract, ());
    let client = BookContractClient::new(&env, &contract_id);

    let result = client.get_book(&1);
    assert!(result.is_none());
}

#[test]
fn test_full_crud_workflow() {
    let env = Env::default();
    let contract_id = env.register(BookContract, ());
    let client = BookContractClient::new(&env, &contract_id);

    let book = client.create_book(
        &String::from_str(&env, "1984"),
        &String::from_str(&env, "George Orwell")
    );
    assert_eq!(book.id, 1);

    let retrieved = client.get_book(&1).unwrap();
    assert_eq!(retrieved.title, String::from_str(&env, "1984"));

    let updated = client.update_book(
        &1,
        &String::from_str(&env, "Animal Farm"),
        &String::from_str(&env, "George Orwell")
    ).unwrap();
    assert_eq!(updated.title, String::from_str(&env, "Animal Farm"));

    let deleted = client.delete_book(&1);
    assert!(deleted);
    
    assert!(client.get_book(&1).is_none());
}