# soroban-handshake-contract

A Soroban smart contract on the Stellar network that enables two parties to form an on-chain agreement (handshake) with cryptographic authorization.

## Description

The Handshake Contract allows two addresses to establish a verifiable, on-chain deal. The proposer initiates the agreement, and only the designated receiver can accept it. The contract enforces strict authorization using Soroban's `require_auth()` — no one can accept or cancel on behalf of another party.

## Features

- `propose(proposer, receiver)` — Proposer initiates a deal with a designated receiver
- `accept(receiver)` — Only the designated receiver can confirm the deal
- `cancel(proposer)` — Proposer can cancel while the deal is still pending
- `get_status()` — Returns current deal status: `None`, `Pending`, or `Agreed`
- `get_parties()` — Returns the proposer and receiver addresses

## State Machine

```
None ──propose()──► Pending ──accept()──► Agreed
                       │
                    cancel()
                       │
                       ▼
                      None
```

## Smart Contract Info

| | |
|---|---|
| **Network** | Stellar Testnet |
| **Contract ID** | `CAICOU5RLXVNITJOCMYT6TGW4PBUKIX46BJZEMN7UZESJO4AYMZAUVWU` |
| **Explorer** | [View on Stellar Lab](https://lab.stellar.org/r/testnet/contract/CAICOU5RLXVNITJOCMYT6TGW4PBUKIX46BJZEMN7UZESJO4AYMZAUVWU) |
| **Language** | Rust (Soroban SDK v22) |
| **IDE** | Soroban Studio (browser-based, zero local setup) |

## Project Structure

```
contracts/
└── handshake/
    └── src/
        ├── lib.rs    # contract logic
        └── test.rs   # unit tests
```

## Build

```bash
stellar contract build
```

Output: `target/wasm32v1-none/release/handshake.wasm`

## Deploy

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/handshake.wasm \
  --source alice \
  --network testnet
```

## Invoke

```bash
# Propose a deal
stellar contract invoke --id <CONTRACT_ID> --source alice --network testnet \
  -- propose --proposer <ALICE_ADDRESS> --receiver <BOB_ADDRESS>

# Check status → "Pending"
stellar contract invoke --id <CONTRACT_ID> --source alice --network testnet \
  -- get_status

# Accept the deal (must be signed by receiver)
stellar contract invoke --id <CONTRACT_ID> --source bob --network testnet \
  -- accept --receiver <BOB_ADDRESS>

# Check status → "Agreed"
stellar contract invoke --id <CONTRACT_ID> --source alice --network testnet \
  -- get_status

# Cancel (only proposer, only while Pending)
stellar contract invoke --id <CONTRACT_ID> --source alice --network testnet \
  -- cancel --proposer <ALICE_ADDRESS>
```

## Author

Elang N