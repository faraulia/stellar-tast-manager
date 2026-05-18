#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Vec, Map};

//  Data Types

/// Status of a task
#[contracttype]
#[derive(Clone, PartialEq)]
pub enum TaskStatus {
    Pending,
    InProgress,
    Done,
}

/// A single task stored on-chain
#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
}

// Storage keys
const TASK_COUNT: soroban_sdk::Symbol = symbol_short!("COUNT");

//  Contract

#[contract]
pub struct TaskManagerContract;

#[contractimpl]
impl TaskManagerContract {
    // CREATE

    /// Add a new task. Returns the new task's ID.
    pub fn create_task(env: Env, title: String, description: String) -> u32 {
        let mut count: u32 = env
            .storage()
            .instance()
            .get(&TASK_COUNT)
            .unwrap_or(0u32);

        let task = Task {
            id: count,
            title,
            description,
            status: TaskStatus::Pending,
        };

        env.storage().instance().set(&count, &task);

        count += 1;
        env.storage().instance().set(&TASK_COUNT, &count);

        // Emit event
        env.events()
            .publish((symbol_short!("create"), count - 1), count - 1);

        count - 1
    }

    // READ

    /// Get a task by ID. Panics if not found.
    pub fn get_task(env: Env, id: u32) -> Task {
        env.storage()
            .instance()
            .get(&id)
            .expect("Task not found")
    }

    /// Get all tasks as a Vec
    pub fn get_all_tasks(env: Env) -> Vec<Task> {
        let count: u32 = env
            .storage()
            .instance()
            .get(&TASK_COUNT)
            .unwrap_or(0u32);

        let mut tasks = Vec::new(&env);
        for id in 0..count {
            if let Some(task) = env.storage().instance().get::<u32, Task>(&id) {
                tasks.push_back(task);
            }
        }
        tasks
    }

    /// Total number of tasks ever created
    pub fn task_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&TASK_COUNT)
            .unwrap_or(0u32)
    }

    // UPDATE

    /// Update a task's title and description.
    pub fn update_task(env: Env, id: u32, title: String, description: String) {
        let mut task: Task = env
            .storage()
            .instance()
            .get(&id)
            .expect("Task not found");

        task.title = title;
        task.description = description;

        env.storage().instance().set(&id, &task);

        env.events()
            .publish((symbol_short!("update"), id), id);
    }

    /// Change only the status of a task.
    pub fn update_status(env: Env, id: u32, status: TaskStatus) {
        let mut task: Task = env
            .storage()
            .instance()
            .get(&id)
            .expect("Task not found");

        task.status = status;

        env.storage().instance().set(&id, &task);

        env.events()
            .publish((symbol_short!("status"), id), id);
    }

    // DELETE

    /// Remove a task by ID.
    pub fn delete_task(env: Env, id: u32) {
        assert!(
            env.storage().instance().has(&id),
            "Task not found"
        );

        env.storage().instance().remove(&id);

        env.events()
            .publish((symbol_short!("delete"), id), id);
    }
}

mod test;