# movie_episode_rental

## Project Title

**movie_episode_rental**

## Project Description

`movie_episode_rental` is a Soroban smart contract for a pay-per-episode movie streaming platform where users rent individual episodes instead of paying for a full monthly subscription.

Today, many streaming services require users to subscribe monthly even when they only want to watch one movie, one series, or a few specific episodes. This creates unnecessary cost for casual viewers and limits flexibility for users who prefer on-demand access.

This dApp moves episode rental logic on-chain. An admin can create movie episodes with a title, rental price, and access duration. A user can rent a specific episode by paying with a Stellar-based token, and the contract records the user’s viewing access until the rental expires. Every rental becomes transparent, verifiable, and auditable on the Stellar ledger.

## Project Vision

The vision of `movie_episode_rental` is to create a flexible, transparent, and user-friendly streaming payment model where viewers only pay for the content they actually watch.

Instead of forcing users into monthly plans, the platform allows them to rent episodes one by one. This is especially useful for short series, independent films, education videos, premium documentaries, and regional content platforms.

By using Stellar and Soroban, the project can support fast, low-cost payments, transparent rental records, and future integration with stablecoins or creator revenue sharing.

## Key Features

### Episode creation

The platform admin can create episodes with an episode title, rental price, and rental duration.

Each episode receives a unique `episode_id` so the frontend can display and manage episodes clearly.

### Pay-per-episode rental

Users can rent only the episode they want to watch.

Instead of subscribing for a full month, the user pays a fixed amount for one specific episode.

### Token-based payment

The contract supports token-based payment through a Stellar asset contract.

When a user rents an episode, the payment is transferred from the user to the admin or platform treasury.

### Time-limited viewing access

Each rental has an expiration ledger.

The frontend can call the contract to check whether a user still has access to a specific episode.

### Access verification

The contract provides a public read function to check whether a user can watch an episode.

If the rental is still valid, the frontend unlocks the video. If the rental has expired, the user must rent again.

### Rental analytics

The contract tracks total rentals, allowing the platform to build dashboards showing rental activity and user demand.

### Transparent rental history

Each rental is stored on-chain with the user address, episode ID, rental time, and expiration time.

This creates a verifiable record for users, creators, and platform operators.

## Contract

* **Network:** Stellar Testnet
* **Contract ID:** `CB6BPLQ3AH6Q7XODP37674JZGRPJ5YTVAK6IZMA5WL44BY22UOTGDR3A`
* **Transaction:** `https://stellar.expert/explorer/testnet/tx/c22240319d652d3d2d3615fdc15e1c0c8246dd06b8d997bdda27b38a11f0dfc3`
* **Scope:** Payment consumer application
* **Smart Contract:** `contracts/notes/src/lib.rs`
* **Built with:** Soroban SDK 25, Rust, Stellar Testnet

## Functions Exposed

### Admin functions

```rust
initialize(admin: Address, payment_token: Address)
```

Initializes the contract with the platform admin and payment token.

```rust
add_episode(title: String, price: i128, duration_ledgers: u32)
```

Creates a new rentable episode.

```rust
update_episode(
    episode_id: u32,
    title: String,
    price: i128,
    duration_ledgers: u32,
    active: bool
)
```

Updates an existing episode’s title, price, rental duration, or active status.

```rust
set_episode_active(episode_id: u32, active: bool)
```

Activates or deactivates an episode.

```rust
update_admin(new_admin: Address)
```

Transfers admin control to a new address.

### User functions

```rust
rent_episode(user: Address, episode_id: u32)
```

Allows a user to rent a specific episode by paying the required token amount.

```rust
has_access(user: Address, episode_id: u32)
```

Checks whether a user currently has valid viewing access to an episode.

### Read functions

```rust
get_admin()
```

Returns the current platform admin address.

```rust
get_payment_token()
```

Returns the payment token contract address.

```rust
get_episode(episode_id: u32)
```

Returns the full episode record.

```rust
get_rental(user: Address, episode_id: u32)
```

Returns the rental record for a user and episode.

```rust
get_total_rentals()
```

Returns the total number of rentals recorded by the contract.

## How It Works

1. The platform admin initializes the contract.
2. The admin adds episodes with price and rental duration.
3. A user connects a Stellar wallet.
4. The user chooses one episode to rent.
5. The contract transfers payment from the user to the admin.
6. The contract stores the rental record.
7. The frontend calls `has_access`.
8. If access is valid, the user can watch the episode.
9. If access expires, the user can rent the episode again.

## Example User Flow

### 1. Admin creates an episode

The admin adds a movie episode such as:

* Title: `Episode 1: Pilot`
* Price: `0.1 XLM`
* Duration: `17280 ledgers`

### 2. User rents the episode

The user pays only for `Episode 1`, instead of buying a monthly subscription.

### 3. Contract records access

The contract stores:

* User address
* Episode ID
* Rental start ledger
* Rental expiration ledger

### 4. Frontend unlocks content

The frontend checks `has_access(user, episode_id)`.

If the result is `true`, the video player is unlocked.

If the result is `false`, the user sees a rent button.

## Problem

Streaming platforms often force users to pay for monthly subscriptions even when they only want to watch one episode or one short series.

This creates a poor experience for casual viewers and makes content access less flexible.

## Solution

`movie_episode_rental` introduces a pay-per-episode model on Stellar.

Users can rent exactly the content they want, while creators and platforms receive transparent on-chain payments.

## Why Stellar

Stellar is a strong fit for this project because it supports fast and low-cost transactions, making small payments practical.

For a pay-per-episode streaming model, users need cheap transactions and quick confirmation. Stellar makes it possible to support micro-rentals, creator payments, stablecoin settlement, and transparent financial records without high transaction fees.

## Target Users

* Movie streaming platforms
* Independent filmmakers
* Short series creators
* Online course platforms
* Premium documentary platforms
* Users who prefer pay-per-view instead of subscriptions
* Content platforms in emerging markets

## Live Demo

* **Network:** Stellar Testnet
* **Contract ID:** `CB6BPLQ3AH6Q7XODP37674JZGRPJ5YTVAK6IZMA5WL44BY22UOTGDR3A`
* **Explorer Transaction:** `https://stellar.expert/explorer/testnet/tx/c22240319d652d3d2d3615fdc15e1c0c8246dd06b8d997bdda27b38a11f0dfc3`

## Future Scope

### Stablecoin payments

Support USDC or other Stellar-based stablecoins so users can rent episodes with a familiar digital dollar payment experience.

### Creator revenue sharing

Automatically split rental revenue between the platform, directors, producers, and content creators.

### NFT access passes

Allow creators to issue limited access passes or collectible viewing rights for premium episodes.

### Bundled rentals

Add support for renting a full season, selected episodes, or creator-curated bundles.

### Frontend streaming portal

Build a Freighter-connected web app where users can browse episodes, connect their wallet, rent content, and watch unlocked videos.

### Mobile viewing experience

Create a mobile companion app where users can rent and watch episodes directly from their phone.

### Analytics dashboard

Build dashboards showing:

* Total rentals
* Most rented episodes
* Total revenue
* Active users
* Expired rentals
* Creator earnings

### Anti-piracy access layer

Integrate off-chain encrypted video storage so only users with valid on-chain rental access can decrypt or stream the content.

## Profile

* **Name:** uyên hoàng
* **Project:** movie_episode_rental
* **Category:** Payment Consumer Application
* **Built with:** Soroban SDK 25, Rust, Stellar Testnet
