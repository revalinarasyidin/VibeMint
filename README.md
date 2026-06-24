# VibeMint: Fan-Driven Audio Streaming

**VibeMint** - A blockchain-powered community platform built on the **Stellar Network** using **Soroban Smart Contracts**. This project aims to reward musicians directly by routing fractional payments from listeners to creators per second of music played.

---

## 📌 Problem Statement
Independent artists lose up to 70% of streaming revenues to major central platforms and middle agents.

Currently, this issue faces several hurdles:
1. **Exploitative Splits:** Centralized streaming networks pay fractions of a penny to indie creators.
2. **Delayed Payouts:** Artists wait months to receive accumulated streaming checks.
3. **Frictionful Access:** Independent creators lack access to global payment infrastructure.

## 🚀 Urgency
Artists struggle to make a living in the digital era. Giving fans direct P2P stream-per-second micropayments puts artist compensation on a direct, immediate model.
* **Direct P2P Support:** Cuts out central intermediaries to direct revenue back to artists.
* **Instant Cash Flows:** Zero payout latency; earnings settle in seconds.

## ✨ Key Features
* **Per-Second Micro-Toll:** Fans pay fraction of stablecoins to creators per second played.
* **Frictionless Streaming Economy:** No delays or month-long revenue aggregation.
* **Auditable Track Ownership:** Track creation logged on-chain.

---

## 🛠 Technical Stack
* **Blockchain:** Stellar Network
* **Smart Contract Engine:** Soroban
* **Language:** Rust
* **Development Environment:** Soroban CLI / Rust toolchain

## 📋 Smart Contract Overview
The contract handles audio track registrations and streaming micropayment settlements:
1. `get_tracks()`: Retrieve all registered audio tracks.
2. `get_earnings(artist)`: Check cumulative earnings balance of an artist.
3. `register_track(artist, title, price_per_second)`: Register a new track with specific per-second pricing.
4. `stream_micro_pay(fan, track_id, duration_seconds)`: Process per-second listener payments to the artist account.

---

## 💡 Future Roadmap
- [ ] **Mobile Audio Player SDK:** Embed micro-payments directly inside mobile music players.
- [ ] **NFT Album Drops:** Allow creators to drop collectible, shareable albums to loyal listeners.
- [ ] **Offline Mode Escrow:** Allow offline playback with secure locally-buffered smart contracts.

---
## Screenshots
<img width="1920" height="1080" alt="image" src="screenshot.png" />

---
Stellar ID: GVNDCJN3JVCJJELBADJG7SMEKCLQDEUZQ2JNZ2WX5XZTOUT2LGUKCYJP
*Developed for the Stellar Community and the advancement of Decentralized Social Economies.*
