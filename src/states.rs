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
