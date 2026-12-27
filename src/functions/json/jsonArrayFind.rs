use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let field = crate::tryf!("jsonArrayFind", text(&args, 0, "field"));
    let wanted = maybe(&args, 1);
    let result = crate::tryf!("jsonArrayFind", text(&args, 2, "resultField"));
    let keys = keys_from(&args, 3);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayFind", crate::error_messages::required(4, "key"));
    }
    with_array("jsonArrayFind", ctx, &keys, |arr| {
        let found = arr.iter().find(|item| same(item, &field, &wanted));
        FnOutput::Text(
            found
                .and_then(|item| item.get(result.as_str()))
                .map(show)
                .unwrap_or_default(),
        )
    })
}
