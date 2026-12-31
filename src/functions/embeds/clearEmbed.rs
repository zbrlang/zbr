use crate::context::Embed;
use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::{parse_index, with_embed};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let idx = match parse_index(args.get(0), "clearEmbed") {
        Ok(i) => i,
        Err(e) => return e,
    };
    with_embed(ctx, idx, |e| *e = Embed::default());
    FnOutput::Empty
}
