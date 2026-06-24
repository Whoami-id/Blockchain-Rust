# Blockchain in Rust

A from-scratch, Bitcoin-style blockchain written in Rust — no blockchain framework, just
the primitives. It implements proof-of-work mining, ECDSA-signed transactions, Bitcoin-style
Base58 wallet addresses, and a small multi-node HTTP network whose peers reach agreement via a
longest-valid-chain rule.

This is a learning project built to understand how a cryptocurrency works end to end, from the
hash of a single block up to distributed consensus between nodes.

## Features

- **Proof-of-work mining** — each block is mined by brute-forcing a nonce until its SHA-256 hash
  begins with a fixed number of leading zero hex digits (difficulty).
- **ECDSA wallets** — key pairs on the NIST P-256 curve (via the `p256` crate); transactions are
  signed by the sender and verified before they enter the pool.
- **Bitcoin-style addresses** — derived `public key → SHA-256 → RIPEMD-160 → version byte →
  Base58`, the same pipeline shape Bitcoin uses for P2PKH addresses.
- **Account/balance model** — an address's balance is computed by replaying every transaction in
  the chain (credits to the recipient, debits from the sender).
- **Multi-node network** — each node runs an `actix-web` HTTP server, auto-discovers its peers on
  localhost, and gossips transactions to them.
- **Distributed consensus** — after a node mines a block it asks its peers to run consensus; each
  peer fetches its neighbors' chains over HTTP and adopts the longest one that passes validation.
- **Browser wallet** — a minimal HTML/JS wallet page (`/wallet`) to generate keys, send funds, and
  poll a balance.
- **Block search** — query the chain by index, hash, previous hash, nonce, timestamp, or
  transaction.

## Architecture

```
src/
├── main.rs                      # boots three nodes (ports 5000/5001/5002), one per thread
├── blockchain/
│   ├── blockchains.rs           # Block, BlockChain, proof-of-work, mining, chain validation
│   ├── transaction.rs           # on-chain transaction + custom binary (de)serialization
│   └── wallet.rs                # ECDSA key pairs, address derivation, sign / verify
└── api_server/
    └── server.rs                # actix-web HTTP API + peer discovery + consensus protocol
```

The core types:

- **`Block`** — `nonce`, `previous_hash`, `time_stamp`, and a list of serialized transactions. Its
  hash is a single SHA-256 over its concatenated fields; the block stores no hash itself, so every
  check recomputes it (a tampered field can't pass validation undetected).
- **`BlockChain`** — a transaction pool plus a `Vec<Block>` and the node's mining address. Mining
  drains the pool into a new block, runs proof-of-work, and appends it.
- **`Wallet`** — wraps a `p256` signing/verifying key pair and the derived Base58 address.

## How consensus works

```
node A:  POST /transaction ─────────────┐  sign + verify, add to pool,
                                         ▼  gossip to peers (/sync_transaction)
node A:  GET  /mining ──► mine a block ──► tell peers to clear their pool (/delete_transactions)
                                         └► send a consensus signal to peers (/concensus)
                                              │
node B:  GET /concensus ──► (after a short delay, to avoid a lock deadlock)
                            fetch each neighbor's /chain ──► adopt the longest chain
                            that passes valid_chain (hash links + proof-of-work)
```

A node only replaces its chain with a neighbor's if that chain is **longer** *and* **valid** —
every block must link to the recomputed hash of its predecessor and satisfy the difficulty target.

## Tech stack

| Concern        | Crate(s)                          |
|----------------|-----------------------------------|
| HTTP server    | `actix-web`, `tokio`              |
| Peer requests  | `reqwest`                         |
| Hashing / PoW  | `sha2` (SHA-256)                  |
| Signatures     | `p256` (ECDSA, NIST P-256)        |
| Addresses      | `ripemd160`, `bs58`, `hex`        |
| Serialization  | `serde`, `serde_json`            |
| Misc           | `rand` / `rand_core`, `regex`, `log` / `env_logger` |

## Getting started

**Prerequisites:** a recent Rust toolchain (`rustup`, stable).

```bash
# build
cargo build

# run — starts three nodes on 127.0.0.1:5000, :5001, :5002
cargo run

# run with logs
RUST_LOG=info cargo run
```

Then open the browser wallet at **http://localhost:5000/wallet** (or `:5001` / `:5002`):
generate a wallet, send funds to another address, hit **/mining** to mine the pending
transactions, and watch the balance update. Because all three nodes discover each other, a block
mined on one propagates to the others via consensus.

## API

All endpoints are served by every node.

| Method | Path                    | Description                                                        |
|--------|-------------------------|-------------------------------------------------------------------|
| GET    | `/`                     | The full chain (all blocks) as JSON.                              |
| GET    | `/wallet`               | The browser wallet UI (HTML).                                    |
| GET    | `/get_wallet`           | Generate a new wallet — returns public key, private key, address. |
| POST   | `/transaction`          | Submit a transaction (keys + recipient + amount); signed and pooled. |
| GET    | `/show_transactions`    | The current pending transaction pool.                            |
| GET    | `/mining`               | Mine the pending pool into a block, then run consensus.          |
| GET    | `/amount/{address}`     | The balance for an address.                                      |
| GET    | `/chain`                | This node's chain as JSON (used by peers during consensus).      |
| GET    | `/ping`                 | Health check (`pong`).                                           |
| POST   | `/sync_transaction`     | Receive a gossiped transaction from a peer.                      |
| GET    | `/delete_transactions`  | Clear the transaction pool (peer-triggered after a mine).        |
| GET    | `/concensus`            | Trigger consensus on this node (peer-triggered).                 |

## Configuration

A few compile-time constants control behaviour:

- **Difficulty** — `DIFFICULTY = 3` leading zero hex characters (`blockchains.rs`).
- **Mining reward** — `MINING_REWARD = 1.0`, paid by the coinbase sender `"THE BLOCKCHAIN"`.
- **Ports** — nodes 5000–5002 (`main.rs`); peer discovery scans the 5000–5003 range.
- **Peer sync interval** — `NEIGHBOR_IP_SYNC_TIME = 20` seconds.

## Scope & limitations

This is an educational implementation that deliberately keeps things simple. Notably:

- **Single** SHA-256 for block hashing (not Bitcoin's double-SHA-256), and **no Merkle tree** —
  transactions are hashed into the block directly.
- **Fixed difficulty** — there is no difficulty retargeting; the target is a hardcoded constant.
- **Account/balance** accounting rather than a UTXO set.
- **In-memory only** — the chain is not persisted to disk.
- **Longest-chain-by-length** consensus, with no fork-choice weighting or reorg history.
- **secp256r1 (P-256)** curve for ECDSA — Bitcoin itself uses secp256k1.

These are simplifications, not a production design — the goal was to build every layer by hand and
make the moving parts legible.
