#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String};

#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub id: u64,
    pub poster: Address,
    pub description_hash: String,
    pub reward: u128,
    pub completed: bool,
    pub worker: Address,
}

#[contracttype]
pub enum TaskKey {
    Count,
    Record(u64),
}

#[contracttype]
pub enum BalanceKey {
    Bal(Address),
}

#[contract]
pub struct CryptoTaskMatch;

#[contractimpl]
impl CryptoTaskMatch {
    // poster creates a task and deposits a reward representation into internal escrow
    pub fn post_task(env: Env, poster: Address, description_hash: String, reward: u128) -> u64 {
        assert!(reward > 0, "reward must be positive");
        let mut count: u64 = env.storage().instance().get(&TaskKey::Count).unwrap_or(0);
        count = count.saturating_add(1);
        env.storage().instance().set(&TaskKey::Count, &count);

        let task = Task {
            id: count,
            poster: poster.clone(),
            description_hash,
            reward,
            completed: false,
            worker: poster.clone(),
        };
        env.storage().instance().set(&TaskKey::Record(count), &task);

        // store poster escrow as simple representation
        let bal_key = BalanceKey::Bal(poster.clone());
        let cur: u128 = env.storage().instance().get(&bal_key).unwrap_or(0u128);
        env.storage().instance().set(&bal_key, &(cur.saturating_add(reward)));

        count
    }

    // worker submits completion; poster confirms to release reward to worker internal balance
    pub fn confirm_and_pay(env: Env, task_id: u64, poster: Address, worker: Address) {
        let mut t: Task = env.storage().instance().get(&TaskKey::Record(task_id)).expect("task not found");
        assert!(!t.completed, "task already completed");
        assert!(poster == t.poster, "only poster can confirm");

        // mark completed and set worker
        t.completed = true;
        t.worker = worker.clone();
        env.storage().instance().set(&TaskKey::Record(task_id), &t);

        // move reward from poster escrow to worker balance
        let poster_key = BalanceKey::Bal(poster.clone());
        let poster_bal: u128 = env.storage().instance().get(&poster_key).unwrap_or(0u128);
        let reward = t.reward;
        let new_poster_bal = poster_bal.checked_sub(reward).expect("insufficient poster escrow");
        env.storage().instance().set(&poster_key, &new_poster_bal);

        let worker_key = BalanceKey::Bal(worker.clone());
        let worker_bal: u128 = env.storage().instance().get(&worker_key).unwrap_or(0u128);
        env.storage().instance().set(&worker_key, &(worker_bal.saturating_add(reward)));
    }

    // participant withdraws their internal balance
    pub fn withdraw(env: Env, who: Address) -> u128 {
        let key = BalanceKey::Bal(who.clone());
        let cur: u128 = env.storage().instance().get(&key).unwrap_or(0u128);
        env.storage().instance().set(&key, &0u128);
        cur
    }

    // view task
    pub fn view_task(env: Env, id: u64) -> Task {
        env.storage().instance().get(&TaskKey::Record(id)).expect("task not found")
    }
}
