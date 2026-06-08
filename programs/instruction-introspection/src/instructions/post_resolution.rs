use anchor_lang::prelude::*;

use crate::{contexts::PostResolution, state::ResolutionTicket};

pub fn post_resolution(_ctx: Context<PostResolution>, _ticket: ResolutionTicket) -> Result<()> {
    Ok(())
}
