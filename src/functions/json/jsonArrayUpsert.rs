use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let field = crate::tryf!("jsonArrayUpsert", text(&args, 0, "field"));
    let wanted = maybe(&args, 1);
    let raw = crate::tryf!("jsonArrayUpsert", text(&args, 2, "json"));
    let item: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            return FnOutput::error(
                "jsonArrayUpsert",
                crate::error_messages::action_failed_reason("parse JSON", &e.to_string()),
            )
        }
    };
    let keys = keys_from(&args, 3);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayUpsert", crate::error_messages::required(4, "key"));
    }
    with_array_mut("jsonArrayUpsert", ctx, &keys, |arr| {
        match arr
            .iter()
            .position(|existing| same(existing, &field, &wanted))
        {
            Some(i) => arr[i] = item,
            None => arr.push(item),
        }
        FnOutput::Empty
    })
}
