use anchor_lang::prelude::*;

pub mod constant;
pub mod states;

use crate::{constant::*, states::*};

declare_id!("Bq57f7mdkR4YiiX3kb6TTJzAe53NN3B7pQiW176B9NHb");

#[program]
pub mod note_dapp {

    //handlers

// for create note
pub fn create_note( ctx:Context<CreateNote> , title:String ,content:Stirng)->Result<()>{

  }
 // for update note
 pub fn update_note(ctx:Context<Updatenote> ,update_title:String , update_content:String)->Result<()>{

 }

 // for delete note
 pub fn delete_note(ctx:Context<Deletenote>)->Result<()>{

 }
}




#[derive(Accounts)]
#[instructions()]
pub struct  CreateNote<'info>{
    // derive pda to store the note
    #[account(
        init ,
        seed =[NOTE_SEED ,authority.key().as_ref()],
        bump ,
        payer = authority,
        space = 8 + 32 +16 +104 + 1004
    )]
    pub note_account :Account<'info , NoteAccount>, 


 pub authority :Signer<'info>,
 pub system_program: Program<'info , System>

}











// this is  the  context of the a ccount to store the st
#[account]
#[derive(Default)]
pub struct Note {
    pub author :Pubkey,
    #[max_len(100)]
    pub title :String,
     #[max_len(1000)]
    pub content:String,
    pub creat_at :i64,
    pub last_update :i64
}
