use anchor_lang::prelude::*;

declare_id!("8V7Q6jL7oSoAfbFsV6S5pN16mGNLKpWqmc69QRtzfXuz");

// ---------- CONTEXTS ----------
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

#[derive(Accounts)]
pub struct AddMark<'info> {
    #[account(mut)]
    pub student: Account<'info, Student>,

    pub signer: Signer<'info>,
}

// ---------- ACCOUNT ----------
#[account]
pub struct Student {
    pub name: String,
    pub semester: u8,
    pub marks: [u16; 10],
    pub marks_count: u8,
    pub average: u16,
}

// ---------- ERRORS ----------
#[error_code]
pub enum CustomError {
    #[msg("Index out of range")]
    IndexOutOfRange,
}

// ---------- PROGRAM ----------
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

    pub fn add_mark(ctx: Context<AddMark>, idx: u8, mark: u16) -> Result<()> {
        let student = &mut ctx.accounts.student;

        require!(idx < 10, CustomError::IndexOutOfRange);

        let i = idx as usize;
        student.marks[i] = mark;

        if idx >= student.marks_count {
            student.marks_count = idx + 1;
        }

        Ok(())
    }
    pub fn compute_average(ctx: Context<AddMark>) -> Result<()> {
        let student = &mut ctx.accounts.student;

        let count = student.marks_count as usize;
        if count == 0 {
            student.average = 0;
            return Ok(());
        }

        let mut sum: u32 = 0;
        for i in 0..count {
            sum += student.marks[i] as u32;
        }

        student.average = (sum / count as u32) as u16;

        Ok(())
    }
}
