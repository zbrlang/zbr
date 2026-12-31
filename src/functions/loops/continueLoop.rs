use crate::context::{DiscordContext, FnOutput};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            ctx.temp_vars
                .lock()
                .await
                .insert("__loop_signal".to_string(), "continue".to_string());
        })
    });
    FnOutput::Empty
}
