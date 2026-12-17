use super::helpers::{output, select_base, MENTIONABLE_SELECT};
use crate::context::{DiscordContext, FnOutput};
use serde_json::Value;

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match select_base("mentionableSelectV2", MENTIONABLE_SELECT, &args) {
        Ok(select) => output(Value::Object(select)),
        Err(e) => e,
    }
}
