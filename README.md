# 🗳️ Decentralized Voting App (Soroban Smart Contract)

## 📌 Project Description
<img width="1920" height="1200" alt="image" src="https://github.com/user-attachments/assets/65aaded8-c7fc-4906-813d-e807a9723729" />


This project is a decentralized voting application built using **Soroban (Stellar Smart Contracts)** and **Rust**.

It demonstrates how blockchain can be used to create a transparent, tamper-proof voting system where results are publicly verifiable and cannot be manipulated.

---

## ⚙️ What it does

The smart contract allows users to:

* Add candidates to the election
* Vote for any candidate
* Retrieve vote counts in real time

All data is stored directly on the **Stellar blockchain**, ensuring transparency and immutability.

---

## ✨ Features

* 🗳️ **Decentralized Voting System**
  No central authority controls the votes

* 🔒 **Immutable Data Storage**
  Votes cannot be changed once recorded

* 📊 **Real-Time Results**
  Anyone can query vote counts instantly

* ⚡ **Lightweight & Efficient**
  Built using Soroban SDK and Rust

* 🌐 **Publicly Verifiable**
  All transactions are visible on blockchain explorers

---

## 🔗 Deployed Smart Contract

* **Network:** Testnet

* **Contract Address:**

  ```
  https://stellar.expert/explorer/testnet/contract/CB4Y6OYEKJQIVNTPJKGK3OXOHAR7CW77ZXHNLBWP2OWL7W2KGCAVRYGI?filter=history
  ```

* **View on Explorer:**
  https://stellar.expert/explorer/testnet/contract/CB4Y6OYEKJQIVNTPJKGK3OXOHAR7CW77ZXHNLBWP2OWL7W2KGCAVRYGI

---

## 🛠️ Tech Stack

* Rust
* Soroban SDK
* Stellar Blockchain

---

## 🚀 Future Improvements

* Add wallet-based authentication (1 user = 1 vote)
* Prevent duplicate voting
* Add voting deadline
* Emit events for transparency
* Build frontend UI (React + Stellar wallet)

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
* Community voting
* Online polling systems

---
