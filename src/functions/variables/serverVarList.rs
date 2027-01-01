use crate::context::{DiscordContext, FnOutput};
use crate::functions::variables::varutil;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let db = crate::tryf!(
        "serverVarList",
        varutil::database(ctx, "serverVarList").map_err(|_| "no database available".to_string())
    );
    let guild = crate::tryf!(
        "serverVarList",
        varutil::guild(ctx, "serverVarList").map_err(|_| crate::error_messages::not_in_guild())
    );
    let bot_id = ctx.bot_id.clone();
    let rows = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(crate::db::list_server_vars(&db, &bot_id, &guild))
    });
    let map: serde_json::Map<String, serde_json::Value> = rows
        .into_iter()
        .map(|(k, v)| (k, serde_json::Value::String(v)))
        .collect();
    FnOutput::Text(serde_json::Value::Object(map).to_string())
}
