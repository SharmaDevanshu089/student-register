use anchor_lang::prelude::*;

declare_id!("8V7Q6jL7oSoAfbFsV6S5pN16mGNLKpWqmc69QRtzfXuz");

#[derive(Accounts)]
pub struct CreateStudent<'info> {
    #[account(
        init,
        payer = signer,
        space = 8 + 100
    )]
    pub student: Account<'info, Student>,

    #[account(mut)]
    pub signer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[account]
pub struct Student {
    pub name: String,
    pub semester: u8,
    pub marks: [u16; 10],
    pub marks_count: u8,
    pub average: u16,
}
#[program]
pub mod student_registration {

    use super::*;

    pub fn create_student(ctx: Context<CreateStudent>, name: String, semester: u8) -> Result<()> {
        let student = &mut ctx.accounts.student;

        student.name = name;
        student.semester = semester;
        student.marks = [0; 10];
        student.marks_count = 0;
        student.average = 0;

        Ok(())
    }
}
