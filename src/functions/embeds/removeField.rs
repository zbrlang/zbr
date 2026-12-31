use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::embeds::helpers::{parse_index, read_embed, with_embed};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let n = crate::tryf!("removeField", int(&args, 0, "field", 1, 25)) as usize;
    let idx = match parse_index(args.get(1), "removeField") {
        Ok(i) => i,
        Err(e) => return e,
    };
    let count = read_embed(ctx, idx, |e| Some(e.fields.len())).unwrap_or(0);
    if n > count {
        return FnOutput::error(
            "removeField",
            format!(
                "the embed has {} field{}, so field {} does not exist",
                count,
                if count == 1 { "" } else { "s" },
                n
            ),
        );
    }
    with_embed(ctx, idx, |e| {
        e.fields.remove(n - 1);
    });
    FnOutput::Empty
}
