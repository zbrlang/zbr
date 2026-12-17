use super::helpers::{parse_index, read_embed, validate_url, with_embed};
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let url = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let index = match parse_index(args.get(1), "authorIcon") {
        Ok(i) => i,
        Err(e) => return e,
    };
    if let Err(e) = validate_url(&url, "authorIcon") {
        return e;
    }
    if read_embed(ctx, index, |e| e.author.clone()).is_none() {
        return FnOutput::error(
            "authorIcon",
            crate::error_messages::requires_set_first("author"),
        );
    }
    with_embed(ctx, index, |e| e.author_icon = Some(url));
    FnOutput::Empty
}
