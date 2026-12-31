use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    use serenity::model::permissions::Permissions;
    let n = int(args, 0, "permissionInteger", 0, i64::MAX)? as u64;
    let separator = sep(args, 1, ", ");
    let names: Vec<String> = Permissions::from_bits_truncate(n)
        .iter_names()
        .map(|(name, _)| {
            name.split('_')
                .map(|part| {
                    let lower = part.to_lowercase();
                    let mut c = lower.chars();
                    c.next()
                        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                        .unwrap_or_default()
                })
                .collect::<String>()
        })
        .collect();
    Ok(names.join(&separator))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("parsePermissions", message),
    }
}
