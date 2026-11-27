use anchor_lang::prelude::*;;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!() ("11111111111111111111111111111111"); // Replace after running \`anchor keys sync\`

#[program]
pub mod sol\_vault {
    
    use super::\*;
    

    /// Deposit SOL into the user's personal vault PDA

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::InvalidAmount);

        let cpi_accounts = Transfer {
            from: ctx.accounts.signer.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
        };
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

        transfer(cpi_ctx, amount)?;
        msg!("Deposited {} lamports to Vault PDA", amount);
        Ok(())
    }

    /// Withdraw SOL from the user's vault PDA back to their wallet
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let vault_lamports = ctx.accounts.vault.lamports();
        require!(amount > 0, VaultError::InvalidAmount);
        require!(vault_lamports >= amount, VaultError::InsufficientFunds);

        let signer_key = ctx.accounts.signer.key();
        let bump = ctx.bumps.vault;
        let seeds: &[&[u8]] = &[b"vault", signer_key.as_ref(), &[bump]];
        let signer_seeds = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.signer.to_account_info(),
        };

        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_ctx = CpitContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);

        transfer(cpi_ctx, amount)?;
        msg!("Withdrew {} lamports from Vault PDA", amount);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Deposit<'info> {

    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault", signer().as_ref()],
        bump,
    )]

    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {

    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault", signer().as_ref()],
        bump,
    )]

    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum VaultError {
    #[msg("Deposit or withdrawal amount must be greater than 0.")]
    InvalidAmount,
    #[msg("Vault has insufficient funds for this withdrawal.")]
    InsufficientFunds,
}


