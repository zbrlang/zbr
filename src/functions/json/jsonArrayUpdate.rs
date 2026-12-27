use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use crate::functions::json::helpers::infer_value;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let field = crate::tryf!("jsonArrayUpdate", text(&args, 0, "field"));
    let wanted = maybe(&args, 1);
    let set_field = crate::tryf!("jsonArrayUpdate", text(&args, 2, "setField"));
    let new_value = infer_value(&maybe(&args, 3));
    let keys = keys_from(&args, 4);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayUpdate", crate::error_messages::required(5, "key"));
    }
    with_array_mut("jsonArrayUpdate", ctx, &keys, |arr| {
        match arr.iter_mut().find(|item| same(item, &field, &wanted)) {
            Some(Value::Object(map)) => {
                map.insert(set_field, new_value);
                FnOutput::Empty
            }
            Some(_) => FnOutput::error("jsonArrayUpdate", "the matching item is not an object"),
            None => FnOutput::Empty,
        }
    })
}
