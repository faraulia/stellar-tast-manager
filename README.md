# 📋 Task Manager DApp

**Task Manager DApp** - Blockchain-Based Decentralized Task Management System

**Author**: faraulia

---

## Project Description

Task Manager DApp is a decentralized smart contract solution built on the Stellar blockchain using Soroban SDK. It provides a secure, immutable platform for managing personal tasks directly on the blockchain. The contract ensures that your data is stored transparently and is only manageable through predefined smart contract functions, eliminating reliance on centralized database providers.

The system allows users to create, read, update, and delete tasks, leveraging the efficiency and security of the Stellar network. Each task is uniquely identified and stored within the contract's instance storage, ensuring data persistence and reliability.

---

## Project Vision

Our vision is to revolutionize personal productivity in the decentralized age by:

- **Decentralizing Task Management**: Moving task tracking from centralized servers to a global, immutable blockchain
- **Ensuring Ownership**: Empowering users to have complete control and ownership over their tasks and data
- **Guaranteeing Immutability**: Providing a permanent, tamper-proof record of tasks that cannot be altered or deleted by third parties
- **Enhancing Transparency**: Leveraging blockchain transparency so every action is verifiable on-chain
- **Building Trustless Systems**: Creating a platform where data integrity is guaranteed by code, not by company promises

We envision a future where digital task management is truly personal and sovereign, empowering individuals with complete autonomy over their digital productivity.

---

## Key Features

- ✅ **Create Task** — Add a new task with a title and description, stored permanently on-chain
- 🔍 **Read Task** — Fetch a single task by ID or retrieve all tasks at once
- ✏️ **Update Task** — Edit a task's title and description at any time
- 🔄 **Update Status** — Change task status between `Pending`, `InProgress`, and `Done`
- 🗑️ **Delete Task** — Permanently remove a task from the blockchain
- 📡 **On-chain Events** — Every CRUD operation emits a blockchain event for full auditability

---

## Deployed Smart Contract Details

| Field | Value |
|-------|-------|
| **Contract ID** | `CAU5YUXGSP2BOEL6AEA47KUON7PT5FJQYSZRVLNHXJYHNAQCHYDUYWXN` |
| **Network** | Stellar Testnet (Soroban) |

---

## Project Structure

```
.
├── src/
│   ├── lib.rs      ← Smart contract (CRUD logic)
│   └── test.rs     ← Unit tests
├── Cargo.toml
└── README.md
```

---

## Getting Started

### Prerequisites

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked stellar-cli
```

### Build

```bash
cargo build --target wasm32-unknown-unknown --release
```

### Test

```bash
cargo test
```

### Deploy to Testnet

```bash
# Generate identity (first time only)
stellar keys generate --global alice --network testnet

# Deploy
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/task_manager.wasm \
  --source alice \
  --network testnet
```

---

## Example Usage (CLI)

```bash
CONTRACT_ID="CAU5YUXGSP2BOEL6AEA47KUON7PT5FJQYSZRVLNHXJYHNAQCHYDUYWXN"

# Create a task
stellar contract invoke \
  --id $CONTRACT_ID --source alice --network testnet \
  -- create_task \
  --title "Build a DApp" \
  --description "Deploy on Stellar testnet"

# Get task #0
stellar contract invoke \
  --id $CONTRACT_ID --source alice --network testnet \
  -- get_task --id 0

# Update status to Done
stellar contract invoke \
  --id $CONTRACT_ID --source alice --network testnet \
  -- update_status --id 0 --status '{"Done": null}'

# Delete task
stellar contract invoke \
  --id $CONTRACT_ID --source alice --network testnet \
  -- delete_task --id 0
```

---

## License

MIT