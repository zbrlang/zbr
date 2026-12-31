use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let user = crate::tryf!("httpBasicAuth", text(&args, 0, "user"));
    let password = crate::tryf!("httpBasicAuth", text(&args, 1, "password"));
    let value = format!(
        "Basic {}",
        STANDARD.encode(format!("{}:{}", user, password))
    );
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            ctx.http_headers
                .lock()
                .await
                .insert("Authorization".to_string(), value);
        })
    });
    FnOutput::Empty
}
