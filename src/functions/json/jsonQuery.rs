use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let path = crate::tryf!("jsonQuery", text(&args, 0, "path"));
    let mut keys: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in path.chars() {
        match c {
            '.' | '[' => {
                if !current.is_empty() {
                    keys.push(std::mem::take(&mut current));
                }
            }
            ']' => {
                if !current.is_empty() {
                    keys.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(c),
        }
    }
    if !current.is_empty() {
        keys.push(current);
    }
    with_value("jsonQuery", ctx, &keys, |found| {
        FnOutput::Text(found.map(show).unwrap_or_default())
    })
}
