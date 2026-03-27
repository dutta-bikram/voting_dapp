# 🗳️ Decentralized Voting App (Soroban Smart Contract)

## 📌 Project Description

This project is a decentralized voting application built using **Soroban (Stellar Smart Contracts)** and **Rust**.

The goal is to create a transparent, tamper-proof voting system where votes are securely recorded on the blockchain and can be publicly verified.

---

## ⚙️ What it does

The smart contract enables:

* Adding candidates to the voting system
* Casting votes for candidates
* Retrieving total votes for each candidate

All voting data is stored on-chain, ensuring integrity and transparency.

---

## ✨ Features

* 🗳️ **Decentralized Voting**
  No central authority controls the voting process

* 🔒 **Tamper-Proof Records**
  Votes once recorded cannot be altered

* 📊 **Real-Time Vote Count**
  Anyone can query current results

* ⚡ **Lightweight Smart Contract**
  Efficient implementation using Soroban SDK

* 🧩 **Extensible Design**
  Can be upgraded with authentication, voter restrictions, and UI

---

## 🛠️ Tech Stack

* Rust
* Soroban SDK
* Stellar Blockchain

---

## 🚀 Future Improvements

* Add voter authentication (one person, one vote)
* Prevent duplicate voting
* Add election deadlines
* Store voter identities securely
* Build a frontend interface

---

## 📂 Project Structure

```
├── src/
│   └── lib.rs
├── Cargo.toml
└── README.md
```

---

## 🧪 Example Usage

### Add Candidate

```
add_candidate("Alice")
```

### Vote

```
vote("Alice")
```

### Get Votes

```
get_votes("Alice") → 5
```

---

## 💡 Use Cases

* Student elections
* DAO governance
* Online polls
* Community decision-making

---
