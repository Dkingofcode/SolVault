use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

// CONCEPT declare_id! macro
// it defines the program on-chain address
// it defines a new Anchor Program and it is used to verify that the 
// correct program is being   


declare_id!("AISATUuisyatuioaugyiuisguyioIUiuaguoiauUYui89st8787");

// CONCEPT: #[program] macro
// This atrribute macro marks the module containing your program's
// instructions
// Each public function becomes an instruction

#[program]
pub mod app_test(){
    use super::*;


    // Instruction 1: Initialize
    // This creates a new vault account for the user
    // COntext provides access to accounts and program metadata
    pub fn Initialize(ctx: Context<Initialize>) -> Result<()> {
       // save the vault to a new variable 
       let vault = &mut ctx.accounts.vault;

       vault.owner = ctx.accounts.user.key();

       vault.bump = ctx.bumps.vault;
       msg!("Vault initialized for owner: {:?}", vault.owner);
       Ok(())
    }

    pub fn Deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
       require!(amount > 0, VaultError::InvalidAmount);

       let accounts = Transfer(
          from: ctx.accounts.user.to_account_info(),
          to: ctx.accounts.vault.to_account_info(),
       );

       let cpi_context = CpiContext::new(
          ctx.accounts.system_program.to_account_info(),
          accounts,
       )

       transfer(cpi_context, amount);

       msg!("User successfully deposited {} lamports in vault", amount);
       Ok(())
    }


    pub fn Withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::InvalidAmount);

        let vault = &ctx.accounts.vault;

        let vault_lamports = vault.to_account_info().lamports;

        require!(vault_lamports >= amount, VaultError::InsufficientFunds);

        let seeds = &[
            b"vault",
            vault.owner.as_ref(),
            &[vault.bump]
        ]

        let signer_seeds = &[&seeds[...]];
    
        let accounts = Transfer(
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.user.to_account_info(),
        );

        let cpi_context = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            accounts,
            signer_seeds
        );

        transfer(cpi_context, amount);

        msg!("{} lamports successfully withdrawn from vault", amount);
    }




// Account STRUCTS: INITIALIZE


#[derive(Accounts)]
pub struct Initialize<'info> {
   
    #[account(
        init,
        payer = user,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", user.key().as_ref()],
        bump
    )]

    pub vault: Account<'info, Vault>

    #[account(mut)]
    pub user: Signer<'info>


    pub system_program: Program<'info, System>
}



// Account STRUCTS: DEPOSIT


#[derive(Accounts)]
pub struct Deposit<'info> {
   
    #[account(
        mut,
        seeds = [b"vault", user.key().as_ref()],
        bump = vault.bump,
    )]

    pub vault: Account<'info, Vault>
   
    #[account(mut)]
    pub user: Signer<'info>


    pub system_program: Program<'info, System>
}




// Account STRUCTS: WITHDRAW


#[derive(Accounts)]
pub struct Withdraw<'info> {
   
   #[account(
        mut,
        seeds = [b"vault", user.key().as_ref()],
        bump = vault.bump,
        has_one = owner
    )]

    pub vault: Account<'info, Vault>,

    #[account(mut)]
    pub user: Signer<'info>,


    pub owner: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>
}


#[account]
#[derive(InitSpace)]
pub struct Vault{
    pub owner: Pubkey,
    pub amount: u8
}



#[error_code]
pub enum VaultError{
    #[msg("Value must be greater than 0")]
    InvalidAmount
    #[msg("Not enough lamports in the vault")]
    InsufficientFunds
}
}
































