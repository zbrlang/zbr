use crate::context::{DiscordContext, FnOutput};

fn plain(c: char) -> Option<char> {
    Some(match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        c if c.is_ascii_alphanumeric() => c,
        _ => return None,
    })
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let text = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("slugify", crate::error_messages::required(1, "text")),
    };
    if text.chars().count() > crate::functions::MAX_TEXT {
        return FnOutput::error(
            "slugify",
            crate::error_messages::too_long(
                1,
                "text",
                crate::functions::MAX_TEXT,
                text.chars().count(),
            ),
        );
    }
    let separator = args.get(1).cloned().unwrap_or_else(|| "-".to_string());
    if separator.chars().count() > 5 {
        return FnOutput::error(
            "slugify",
            crate::error_messages::too_long(2, "separator", 5, separator.chars().count()),
        );
    }

    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in text.to_lowercase().chars() {
        match plain(c) {
            Some(p) => current.push(p),
            None => {
                if !current.is_empty() {
                    words.push(std::mem::take(&mut current));
                }
            }
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    FnOutput::Text(words.join(&separator))
}
