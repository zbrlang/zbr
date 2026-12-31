use crate::context::{DiscordContext, FnOutput};

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    Ok(tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            ctx.temp_vars
                .lock()
                .await
                .get("__http_latency")
                .cloned()
                .unwrap_or_else(|| "0".to_string())
        })
    }))
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("httpLatency", message),
    }
}
