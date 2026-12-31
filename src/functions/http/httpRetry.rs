use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let n = crate::tryf!("httpRetry", int(&args, 0, "count", 0, 5));
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            ctx.temp_vars
                .lock()
                .await
                .insert("__http_retry".to_string(), n.to_string());
        })
    });
    FnOutput::Empty
}
