use super::helpers::{get_mut_at_path, with_json};
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let keys: Vec<String> = args.into_iter().filter(|s| !s.is_empty()).collect();
    if keys.is_empty() {
        return FnOutput::error("jsonArrayUnique", "at least one key is required");
    }

    with_json(ctx, |obj| match obj {
        None => FnOutput::error(
            "jsonArrayUnique",
            crate::error_messages::requires_first("ZjsonParse or ZjsonArray"),
        ),
        Some(root) => match get_mut_at_path(root, &keys) {
            Some(serde_json::Value::Array(arr)) => {
                let mut kept: Vec<serde_json::Value> = Vec::with_capacity(arr.len());
                for item in arr.drain(..) {
                    if !kept.contains(&item) {
                        kept.push(item);
                    }
                }
                *arr = kept;
                FnOutput::Empty
            }
            Some(_) => FnOutput::error("jsonArrayUnique", "target is not an array"),
            None => FnOutput::error("jsonArrayUnique", "key path not found"),
        },
    })
}
