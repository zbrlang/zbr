use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let token = crate::tryf!("httpBearer", text(&args, 0, "token"));
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            ctx.http_headers
                .lock()
                .await
                .insert("Authorization".to_string(), format!("Bearer {}", token));
        })
    });
    FnOutput::Empty
}
