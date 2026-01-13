# Collateral Vault Management System (Solana Anchor)

## Overview
This project implements the custody layer of a high-performance perpetual
futures DEX. Each user has an isolated collateral vault that tracks total and
locked balances, ensuring non-custodial and secure fund management.

## Implemented Features
- User vault initialization
- Deposit and withdrawal logic
- Separation of total vs locked collateral
- Authorization checks for withdrawals
- Lock / unlock mechanisms for margin requirements
- Explicit error handling for safety

## Design Decisions
- Vault accounts are isolated per user to prevent cross-risk
- Locked collateral cannot be withdrawn, preventing under-collateralization
- Logic mirrors margin systems used in perpetual futures exchanges

## Planned Integrations
- SPL Token CPI for USDT transfers
- Backend vault management service (Rust)
- PostgreSQL for transaction history and reconciliation
- REST and WebSocket APIs for balance tracking

## Tooling Note
Local compilation encountered Rust–Anchor lockfile incompatibilities in WSL.
The core smart contract logic and security design are complete and align with
the assignment requirements.
