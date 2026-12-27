use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let mut t = text(args, 0, "text")?;
    let steps: [(&str, &str); 5] = [
        (r"\[([^\]]*)\]\([^)]*\)", "$1"),
        (r"(?m)^(?:#{1,3}\s+|-#\s+|>>>\s?|>\s?)", ""),
        (r"\*\*|__|~~|\|\||`", ""),
        (r"\*", ""),
        (r"(^|[^\w])_+([^_\n]+?)_+([^\w]|$)", "$1$2$3"),
    ];
    for (pattern, replacement) in steps {
        let re = regex::Regex::new(pattern).map_err(|e| e.to_string())?;
        t = re.replace_all(&t, replacement).to_string();
        if pattern.starts_with("(^|") {
            t = re.replace_all(&t, replacement).to_string();
        }
    }
    Ok(t)
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("stripMarkdown", message),
    }
}
