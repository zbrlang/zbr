use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::{parse_index, read_embed};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let idx = match parse_index(args.get(0), "embedFieldCount") {
        Ok(i) => i,
        Err(e) => return e,
    };
    FnOutput::Text(
        read_embed(ctx, idx, |e| Some(e.fields.len()))
            .unwrap_or(0)
            .to_string(),
    )
}
