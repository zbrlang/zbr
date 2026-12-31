use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = crate::tryf!("httpFormField", text(&args, 0, "name"));
    let value = maybe(&args, 1);
    let pair = url::form_urlencoded::Serializer::new(String::new())
        .append_pair(&name, &value)
        .finish();
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let mut vars = ctx.temp_vars.lock().await;
            let entry = vars.entry("__http_form".to_string()).or_default();
            if !entry.is_empty() {
                entry.push('&');
            }
            entry.push_str(&pair);
        })
    });
    FnOutput::Empty
}
