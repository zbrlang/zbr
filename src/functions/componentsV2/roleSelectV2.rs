use super::helpers::{output, select_base, ROLE_SELECT};
use crate::context::{DiscordContext, FnOutput};
use serde_json::Value;

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match select_base("roleSelectV2", ROLE_SELECT, &args) {
        Ok(select) => output(Value::Object(select)),
        Err(e) => e,
    }
}
