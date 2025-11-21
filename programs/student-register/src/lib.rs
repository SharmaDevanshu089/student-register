use anchor_lang::prelude::*;

declare_id!("26t42EvQPE6f9XWf3kv1rZFkzw9fWKw2VGFDVXDJ5DNc");

#[program]
pub mod student_register {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
