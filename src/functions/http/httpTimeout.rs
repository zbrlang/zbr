use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let n = crate::tryf!("httpTimeout", int(&args, 0, "seconds", 1, 25));
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            ctx.temp_vars
                .lock()
                .await
                .insert("__http_timeout".to_string(), n.to_string());
        })
    });
    FnOutput::Empty
}
