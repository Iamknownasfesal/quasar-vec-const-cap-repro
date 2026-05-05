#![cfg_attr(not(test), no_std)]

use quasar_lang::prelude::*;

declare_id!("EMuVdjyypk8CYzQRnj6Km8ptxLrD59LvrUz59eftm4g");

pub const MAX_SIGNERS: usize = 10;

// === The bug ===
//
// Swap `MAX_SIGNERS` for the literal `10` on the line below and `quasar build`
// passes. Leave it as `MAX_SIGNERS` and you get two confusing errors at the
// `set_inner` call inside `Initialize::initialize`, neither of which mentions
// `Vec` or this line.
#[account(discriminator = 1, set_inner)]
#[seeds(b"vault", id: Address)]
pub struct Vault {
    pub id: Address,
    pub signers: Vec<Address, MAX_SIGNERS>,
}

#[derive(Accounts)]
pub struct Initialize {
    #[account(mut)]
    pub payer: Signer,
    #[account(init, payer = payer, address = Vault::seeds(payer.address()))]
    pub vault: Account<Vault>,
    pub rent: Sysvar<Rent>,
    pub system_program: Program<SystemProgram>,
}

impl Initialize {
    #[inline(always)]
    pub fn initialize(&mut self) -> Result<(), ProgramError> {
        // Dynamic-account form: `Inner` carries `&[T]` for the Vec field, and
        // `set_inner` takes `(inner, payer, lpb, threshold)` so the runtime
        // can realloc the tail. This is what `examples/multisig` uses with
        // `Vec<Address, 10>` (literal). With `MAX_SIGNERS` the macro silently
        // emits the fixed-account shape instead, which is what the errors
        // below complain about.
        self.vault.set_inner(
            VaultInner {
                id: *self.payer.address(),
                signers: &[],
            },
            self.payer.to_account_view(),
            self.rent.lamports_per_byte(),
            self.rent.exemption_threshold_raw(),
        )
    }
}

#[program]
mod quasar_vec_const_cap_repro {
    use super::*;

    #[instruction(discriminator = 0)]
    pub fn initialize(ctx: Ctx<Initialize>) -> Result<(), ProgramError> {
        ctx.accounts.initialize()
    }
}
