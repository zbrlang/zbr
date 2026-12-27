use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = maybe(args, 0);
    let https_only = flag(args, 1);
    let valid = !t.is_empty()
        && t.contains("://")
        && !t.chars().any(char::is_whitespace)
        && match url::Url::parse(&t) {
            Ok(u) => {
                (u.scheme() == "https" || (!https_only && u.scheme() == "http"))
                    && match u.host() {
                        Some(url::Host::Domain(d)) => {
                            d.contains('.') && !d.starts_with('.') && !d.ends_with('.')
                        }
                        Some(_) => true,
                        None => false,
                    }
            }
            Err(_) => false,
        };
    Ok(yes(valid))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("isValidURL", message),
    }
}
