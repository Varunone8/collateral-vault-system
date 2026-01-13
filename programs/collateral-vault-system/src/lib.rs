use anchor_lang::prelude::*;

declare_id!("DpzzwGzbbbrH4MLwuXrBFXiA8RCtBJ3C2SHEafHxoJAW");

#[program]
pub mod collateral_vault_system {
    use super::*;

    // Initialize a vault for a user
    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.owner = ctx.accounts.user.key();
        vault.total_balance = 0;
        vault.locked_balance = 0;
        Ok(())
    }

    // Deposit collateral
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.total_balance = vault
            .total_balance
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        Ok(())
    }

    // Withdraw available collateral (not locked)
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;

        let available = vault
            .total_balance
            .checked_sub(vault.locked_balance)
            .ok_or(VaultError::InvalidAmount)?;

        require!(available >= amount, VaultError::InsufficientBalance);

        vault.total_balance -= amount;
        Ok(())
    }

    // Lock collateral (used for margin / positions)
    pub fn lock_collateral(ctx: Context<LockCollateral>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;

        let available = vault
            .total_balance
            .checked_sub(vault.locked_balance)
            .ok_or(VaultError::InvalidAmount)?;

        require!(available >= amount, VaultError::InsufficientBalance);

        vault.locked_balance += amount;
        Ok(())
    }

    // Unlock collateral
    pub fn unlock_collateral(ctx: Context<UnlockCollateral>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;

        require!(vault.locked_balance >= amount, VaultError::InvalidAmount);

        vault.locked_balance -= amount;
        Ok(())
    }
}

#[account]
pub struct Vault {
    pub owner: Pubkey,
    pub total_balance: u64,
    pub locked_balance: u64,
}

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,
        space = 8 + 32 + 8 + 8
    )]
    pub vault: Account<'info, Vault>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, has_one = owner)]
    pub vault: Account<'info, Vault>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = owner)]
    pub vault: Account<'info, Vault>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct LockCollateral<'info> {
    #[account(mut, has_one = owner)]
    pub vault: Account<'info, Vault>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct UnlockCollateral<'info> {
    #[account(mut, has_one = owner)]
    pub vault: Account<'info, Vault>,
    pub owner: Signer<'info>,
}

#[error_code]
pub enum VaultError {
    #[msg("Insufficient available balance")]
    InsufficientBalance,

    #[msg("Invalid amount")]
    InvalidAmount,

    #[msg("Arithmetic overflow")]
    Overflow,
}
