#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Events, vec, Env, IntoVal, String};

fn setup() -> (Env, TaskManagerContractClient<'static>) {
    let env = Env::default();
    let contract_id = env.register_contract(None, TaskManagerContract);
    let client = TaskManagerContractClient::new(&env, &contract_id);
    (env, client)
}

// ─────────────────────────────────────────────
//  CREATE
// ─────────────────────────────────────────────

#[test]
fn test_create_task() {
    let (env, client) = setup();

    let id = client.create_task(
        &String::from_str(&env, "Buy groceries"),
        &String::from_str(&env, "Milk, eggs, bread"),
    );

    assert_eq!(id, 0);
    assert_eq!(client.task_count(), 1);
}

#[test]
fn test_create_multiple_tasks() {
    let (env, client) = setup();

    client.create_task(
        &String::from_str(&env, "Task A"),
        &String::from_str(&env, "Desc A"),
    );
    client.create_task(
        &String::from_str(&env, "Task B"),
        &String::from_str(&env, "Desc B"),
    );

    assert_eq!(client.task_count(), 2);
}

// ─────────────────────────────────────────────
//  READ
// ─────────────────────────────────────────────

#[test]
fn test_get_task() {
    let (env, client) = setup();

    client.create_task(
        &String::from_str(&env, "Learn Soroban"),
        &String::from_str(&env, "Build a CRUD smart contract"),
    );

    let task = client.get_task(&0);
    assert_eq!(task.id, 0);
    assert_eq!(task.title, String::from_str(&env, "Learn Soroban"));
    assert_eq!(task.status, TaskStatus::Pending);
}

#[test]
fn test_get_all_tasks() {
    let (env, client) = setup();

    client.create_task(
        &String::from_str(&env, "Task 1"),
        &String::from_str(&env, ""),
    );
    client.create_task(
        &String::from_str(&env, "Task 2"),
        &String::from_str(&env, ""),
    );

    let all = client.get_all_tasks();
    assert_eq!(all.len(), 2);
}

#[test]
#[should_panic(expected = "Task not found")]
fn test_get_nonexistent_task() {
    let (_env, client) = setup();
    client.get_task(&99);
}

// ─────────────────────────────────────────────
//  UPDATE
// ─────────────────────────────────────────────

#[test]
fn test_update_task() {
    let (env, client) = setup();

    client.create_task(
        &String::from_str(&env, "Old Title"),
        &String::from_str(&env, "Old Desc"),
    );

    client.update_task(
        &0,
        &String::from_str(&env, "New Title"),
        &String::from_str(&env, "New Desc"),
    );

    let task = client.get_task(&0);
    assert_eq!(task.title, String::from_str(&env, "New Title"));
    assert_eq!(task.description, String::from_str(&env, "New Desc"));
}

#[test]
fn test_update_status() {
    let (env, client) = setup();

    client.create_task(
        &String::from_str(&env, "Deploy contract"),
        &String::from_str(&env, "Deploy to testnet"),
    );

    client.update_status(&0, &TaskStatus::InProgress);
    assert_eq!(client.get_task(&0).status, TaskStatus::InProgress);

    client.update_status(&0, &TaskStatus::Done);
    assert_eq!(client.get_task(&0).status, TaskStatus::Done);
}

#[test]
#[should_panic(expected = "Task not found")]
fn test_update_nonexistent_task() {
    let (env, client) = setup();
    client.update_task(
        &99,
        &String::from_str(&env, "X"),
        &String::from_str(&env, "Y"),
    );
}

// ─────────────────────────────────────────────
//  DELETE
// ─────────────────────────────────────────────

#[test]
fn test_delete_task() {
    let (env, client) = setup();

    client.create_task(
        &String::from_str(&env, "Temp task"),
        &String::from_str(&env, "Will be deleted"),
    );

    client.delete_task(&0);
    // Task count is NOT decremented (IDs stay stable), but task is removed
}

#[test]
#[should_panic(expected = "Task not found")]
fn test_delete_then_get() {
    let (env, client) = setup();

    client.create_task(
        &String::from_str(&env, "Doomed task"),
        &String::from_str(&env, ""),
    );

    client.delete_task(&0);
    client.get_task(&0); // should panic
}

#[test]
#[should_panic(expected = "Task not found")]
fn test_delete_nonexistent_task() {
    let (_env, client) = setup();
    client.delete_task(&42);
}