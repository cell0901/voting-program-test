use anchor_lang::prelude::*;

declare_id!("FUgXxVSu8chaiCatSwvFhcBAaZgBHTchXFohERx1bXwi");

#[program]
pub mod voting {
    use super::*;

    pub fn init_poll(ctx: Context<InitPoll>, poll_id:u64, start:u64, end:u64, name: String, description: String ) -> Result<()> { // every achor program function has
        // context first with the accounts required
        msg!("Greetings from: {:?}", ctx.program_id);
        let poll = &mut ctx.accounts.poll_account;
        poll.poll_description = description;
        poll.poll_name= name;
        poll.poll_voting_start= start;
        poll.poll_voting_end= end;

        Ok(())
    }

    pub fn init_candidate (ctx: Context<InitCandidate>,_poll_id: u64, name: String) -> Result<()>{
        let candidate = &mut ctx.accounts.candidate_account;
        candidate.candidate_name = name;
        ctx.accounts.poll_account.poll_option_index += 1; // when creating candidate. increase the
        // number of options in poll account state
        candidate.candidate_votes = 0; // first intialize of candidate should be 0
        
        Ok(())
    }

    pub fn vote (ctx: Context<Vote>, _poll_id:u64, _candidate: String) -> Result<()> {
       let candidate = &mut ctx.accounts.candidate_account;
        let current_time = Clock::get()?.unix_timestamp; // clock gets time from solaan crate 
        if current_time > (ctx.accounts.poll_account.poll_voting_end as i64) {
           // return an error  
        return Err(ErrorCode::VotingEnded.into());
        }

        if current_time <= (ctx.accounts.poll_account.poll_voting_start as i64) {
            // voting not started yet
        return Err(ErrorCode::VotingNotStarted.into());
        }
        
        candidate.candidate_votes += 1;

     Ok(())
    }
}


// candidate instruction accounts context
#[derive(Accounts)]
#[instruction(poll_id:u64, candidate: String)]
pub struct InitCandidate <'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    
    #[account(
        mut, // everytime we intialize a new candidate it gonna increase the value of poll index
        seeds = [b"poll".as_ref(), poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll_account: Account<'info, PollAccount>,

    #[account(
        init,
        payer = signer,
        space = 8 + PollCandidates::INIT_SPACE,
        seeds = [poll_id.to_le_bytes().as_ref(), candidate.as_ref()],
        bump
    )]
    pub candidate_account: Account<'info, PollCandidates>,

    pub system_program: Program<'info, System>
}

#[derive(Accounts)]
#[instruction(poll_id:u64)]
pub struct InitPoll<'info>{ // it will have all accounts that u want to interact with its instruction
    #[account(mut)] // this is mut because the data for this account can change which is balance
    // for txn fees
    pub signer: Signer<'info>,

    #[account(init, payer = signer, // payer is the rent for the account to store data 
        space = 8 + PollAccount::INIT_SPACE,
        seeds = [b"poll".as_ref(), poll_id.to_le_bytes().as_ref()],
        bump

    )] 
    pub poll_account: Account<'info, PollAccount>, // mapping back the poll account struct defiend
    // below
    pub system_program: Program<'info, System>

}

#[derive(Accounts)]
#[instruction(poll_id:u64, candidate: String)]
pub struct Vote <'info> {

    #[account(mut)]
    pub signer: Signer<'info>, 

    #[account(
        mut,
        seeds = [b"poll".as_ref(), poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll_account: Account<'info, PollAccount>,

    #[account(
        mut,
        seeds = [poll_id.to_le_bytes().as_ref(), candidate.as_ref()],
        bump
    )]
    pub candidate_account: Account<'info, PollCandidates>

}


#[account]
#[derive(InitSpace)] // storing string in account need to upfront give the space to chain to
// calculate the rent to store something 
pub struct PollAccount {
    #[max_len(32)]
    pub poll_name: String,
    #[max_len(280)]
    pub poll_description: String,
    pub poll_voting_start: u64, // voting start time 
    pub poll_voting_end: u64, // voting ending time
    pub poll_option_index: u64,
}

#[account]
#[derive(InitSpace)]
pub struct PollCandidates {
    #[max_len(32)]
    pub candidate_name: String,
    pub candidate_votes: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("voting has not started")]
    VotingNotStarted,

    #[msg("voting has ended")]
    VotingEnded
}



