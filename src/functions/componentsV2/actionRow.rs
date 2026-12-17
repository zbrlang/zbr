use super::helpers::{
    children, output, ACTION_ROW, BUTTON, MENTIONABLE_SELECT, ROLE_SELECT, STRING_SELECT,
    USER_SELECT,
};
use crate::context::{DiscordContext, FnOutput};
use serde_json::{json, Value};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    if args.len() > 5 {
        return FnOutput::error("actionRow", "a row can have at most 5 buttons");
    }
    let components = match children(
        "actionRow",
        &args,
        0,
        &[
            BUTTON,
            STRING_SELECT,
            USER_SELECT,
            ROLE_SELECT,
            MENTIONABLE_SELECT,
        ],
    ) {
        Ok(c) => c,
        Err(e) => return e,
    };

    let kinds: Vec<u64> = components
        .iter()
        .map(|c| c.get("type").and_then(Value::as_u64).unwrap_or(0))
        .collect();
    let has_select = kinds.iter().any(|k| *k != BUTTON);
    if has_select && kinds.len() > 1 {
        return FnOutput::error(
            "actionRow",
            "a row holds either up to 5 buttons or a single select menu",
        );
    }

    output(json!({ "type": ACTION_ROW, "components": components }))
}
