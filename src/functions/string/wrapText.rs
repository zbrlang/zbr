use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let width = int(args, 1, "width", 2, 2000)? as usize;
    let mut lines: Vec<String> = Vec::new();
    for line in t.split('\n') {
        let mut current = String::new();
        let mut current_len = 0usize;
        for word in line.split_whitespace() {
            let mut word = word;
            let mut word_len = word.chars().count();
            while word_len > width {
                if current_len > 0 {
                    lines.push(std::mem::take(&mut current));
                    current_len = 0;
                }
                let cut: String = word.chars().take(width).collect();
                word = &word[cut.len()..];
                lines.push(cut);
                word_len = word.chars().count();
            }
            if word_len == 0 {
                continue;
            }
            if current_len == 0 {
                current.push_str(word);
                current_len = word_len;
            } else if current_len + 1 + word_len <= width {
                current.push(' ');
                current.push_str(word);
                current_len += 1 + word_len;
            } else {
                lines.push(std::mem::take(&mut current));
                current.push_str(word);
                current_len = word_len;
            }
        }
        lines.push(current);
    }
    Ok(lines.join("\n"))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("wrapText", message),
    }
}
