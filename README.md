# Salama Escrow
A milestone-backed smart contract settlement system built on Stellar for cross-border gig economy protection.

## Problem & Solution
Freelancers working internationally lose thousands of dollars annually to client non-payment and predatory legacy settlement platforms. Salama Escrow allows trustless security by letting clients lock stablecoin payments within an immutable contract runtime that releases assets directly to workers once deliverables pass programmatic verification parameters.

## Timeline
* **Week 1:** Core Soroban contract construction, payload assertions, and localized unit-testing suite completions.
* **Week 2:** Frontend integration utilizing Stellar wallets (Freighter/Albedo) and anchor endpoints for M-Pesa payouts.

## Stellar Features Used
* Soroban Smart Contracts
* Native Token Interface Wrapper (USDC Tracking)
* Network Authentication & Ledger Verification Keys

## Vision & Purpose
To bring operational stability, lower settlement barriers, and true payment protection to standard service contractors across emerging global markets without rent-seeking platforms.

## Prerequisites
* Rust v1.75.0 or later
* Soroban CLI installed locally

## How to Build
```bash
soroban contract build
```

## Deployed Contract

| Field | Value |
|-------|-------|
| Contract ID | `CCWVZUJEMWCBKAOJCISC22FVDDU3ZH4UL2ETCYX5BKVSU7OT27UIPJQQ` |
| Network | testnet |
| Explorer | [View on stellar.expert](https://stellar.expert/explorer/testnet/contract/CCWVZUJEMWCBKAOJCISC22FVDDU3ZH4UL2ETCYX5BKVSU7OT27UIPJQQ) |
| Deploy Tx | [View transaction](https://stellar.expert/explorer/testnet/tx/4ab090c6074ba4d50c3738fbf9c6169b9f5ea03c41af4eb1c28d01d5d837f523) |
| Deployed | 2026-06-26 08:04:12 UTC |
| Wallet | freighter (`GDCW…JQH3`) |

![Screenshot 2026-06-26 160750_2.png](./assets/Screenshot%202026-06-26%20160750_2.png)
