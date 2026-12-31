use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::{parse_index, read_embed};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let idx = match parse_index(args.get(0), "embedLength") {
        Ok(i) => i,
        Err(e) => return e,
    };
    FnOutput::Text(
        read_embed(ctx, idx, |e| {
            let count = |s: &Option<String>| s.as_ref().map(|v| v.chars().count()).unwrap_or(0);
            let fields: usize = e
                .fields
                .iter()
                .map(|f| f.name.chars().count() + f.value.chars().count())
                .sum();
            Some(
                count(&e.title)
                    + count(&e.description)
                    + count(&e.footer)
                    + count(&e.author)
                    + fields,
            )
        })
        .unwrap_or(0)
        .to_string(),
    )
}
