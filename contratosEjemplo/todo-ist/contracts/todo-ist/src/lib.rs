#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Book {
    pub id: u32,
    pub title: String,
    pub author: String,
}

#[contract]
pub struct BookContract;

#[contractimpl]
impl BookContract {
    pub fn create_book(env: Env, title: String, author: String) -> Book {
        let counter_key = symbol_short!("COUNTER");
        let mut counter: u32 = env.storage().instance().get(&counter_key).unwrap_or(0);
        counter += 1;
        
        let book = Book {
            id: counter,
            title: title.clone(),
            author: author.clone(),
        };
        
        env.storage().instance().set(&counter, &book);
        
        env.storage().instance().set(&counter_key, &counter);
        
        book
    }
    
    pub fn get_book(env: Env, id: u32) -> Option<Book> {
        env.storage().instance().get(&id)
    }
    
    pub fn update_book(env: Env, id: u32, new_title: String, new_author: String) -> Option<Book> {
        if let Some(_) = env.storage().instance().get::<_, Book>(&id) {
            let updated_book = Book {
                id,
                title: new_title,
                author: new_author,
            };
            
            env.storage().instance().set(&id, &updated_book);
            Some(updated_book)
        } else {
            None
        }
    }
    
    pub fn delete_book(env: Env, id: u32) -> bool {
        if env.storage().instance().has(&id) {
            env.storage().instance().remove(&id);
            true
        } else {
            false
        }
    }
    
    pub fn get_total_books(env: Env) -> u32 {
        let counter_key = symbol_short!("COUNTER");
        env.storage().instance().get(&counter_key).unwrap_or(0)
    }
}

mod test;