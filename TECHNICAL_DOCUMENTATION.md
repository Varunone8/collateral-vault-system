# Collateral Vault Management System – Technical Documentation

## 1. System Architecture

This system represents the custody layer of a high-performance perpetual
futures DEX. Each user owns an isolated collateral vault controlled by a
Solana smart contract (PDA-based).

Users deposit USDT into vaults, which are later used as collateral for
leveraged trading positions. The vault program ensures strict separation
between locked and available collateral.

### Architecture Overview
- PDA-based vault per user
- Program-controlled token custody
- Margin-based locking via CPI
- Secure withdrawals with balance checks

### PDA Derivation Scheme
Vault PDA:
- seeds = ["vault", user_pubkey]
- bump used for deterministic address derivation

This ensures isolation and prevents cross-user fund access.

### CPI Flow
- User deposits → Vault Program → SPL Token Program
- Position Manager → CPI → Vault Program (lock/unlock collateral)

### Security Model
- Vaults owned by program, not user
- Withdrawals restricted to vault owner
- Locked collateral cannot be withdrawn
- Atomic state updates prevent race conditions

---

## 2. Smart Contract Documentation

### Account Structures

#### CollateralVault
- owner: Pubkey
- total_balance: u64
- locked_balance: u64
- available_balance: u64
- bump: u8

### Instructions
- initialize_vault
- deposit
- withdraw
- lock_collateral
- unlock_collateral

### Authority Validation
- Only vault owner can withdraw
- Lock/unlock operations intended via CPI from authorized programs

---

## 3. SPL Token Integration (Design)

- Uses associated token accounts for USDT
- Token transfers executed via SPL Token CPI
- Vault token account owned by PDA
- Error handling prevents partial state updates

---

## 4. Backend Service Design (Planned)

### Core Components
- VaultManager: vault lifecycle and balance queries
- BalanceTracker: reconcile on-chain vs off-chain balances
- CPIManager: interface for lock/unlock calls
- VaultMonitor: anomaly and TVL tracking

### Planned APIs
- POST /vault/initialize
- POST /vault/deposit
- POST /vault/withdraw
- GET /vault/balance/:user
- GET /vault/transactions/:user

---

## 5. Database Schema (Planned)

Tables:
- vaults (owner, balances, status)
- transactions (deposit, withdraw, lock, unlock)
- balance_snapshots
- audit_logs

---

## 6. Security Analysis

### Threat Model
- Unauthorized withdrawals
- Double-spending attempts
- CPI abuse
- Integer overflow / underflow

### Mitigations
- PDA ownership enforcement
- Authority checks
- Balance validation
- Atomic instruction execution

---

## 7. Scope Clarification

This submission focuses on the on-chain custody layer of the protocol.
Backend services, APIs, and infrastructure are designed conceptually and
documented but kept out of scope due to time and tooling constraints.
