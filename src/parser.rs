use crate::ast::Node;
use crate::context::FnMeta;
use std::collections::HashMap;

fn strip_inline_comments(line: &str) -> &str {
    let mut depth = 0i32;
    let mut chars = line.char_indices().peekable();

    while let Some((i, ch)) = chars.next() {
        // Match the parser's existing escape handling: \{, \}, \;, \\, and \Z are treated
        // as literals, and the escaped characters must not affect depth or parsing.
        if ch == '\\' {
            if let Some(&(_, next)) = chars.peek() {
                if next == '{' || next == '}' || next == ';' || next == '\\' || next == 'Z' {
                    chars.next(); // consume the escaped character
                    continue;
                }
            }
        }

        match ch {
            '{' => {
                depth += 1;
            }
            '}' => {
                depth -= 1;
            }
            '/' if depth == 0 && !line[..i].ends_with(':') => {
                if let Some(&(_, next)) = chars.peek() {
                    if next == '/' {
                        return line[..i].trim_end();
                    }
                }
            }
            _ => {}
        }
    }

    line
}

pub fn parse_line(line: &str, registry: Option<&HashMap<String, FnMeta>>) -> Option<Node> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    if line.starts_with("//") {
        return None;
    }

    let line = strip_inline_comments(line);
    if line.is_empty() {
        return None;
    }

    let segments = parse_template(line, registry);
    if segments.is_empty() {
        return None;
    }
    if segments.len() == 1 {
        return Some(segments.into_iter().next().unwrap());
    }

    Some(Node::Concat(segments))
}

fn is_escapable(c: char) -> bool {
    matches!(c, '{' | '}' | ';' | '\\' | 'Z')
}

fn parse_template(line: &str, registry: Option<&HashMap<String, FnMeta>>) -> Vec<Node> {
    let mut segments = Vec::new();
    let mut chars = line.char_indices().peekable();
    let mut current = String::new();

    while let Some((i, ch)) = chars.next() {
        // Escape sequences: \{ → {, \} → }, \; → ;, \\ → \, \Z... → Z...
        if ch == '\\' {
            if let Some(&(_, next)) = chars.peek() {
                if next == 'Z' {
                    chars.next(); // Consume 'Z'
                    current.push('Z');
                    // Consume the rest of the identifier
                    while let Some(&(_, next_c)) = chars.peek() {
                        if next_c.is_alphanumeric() {
                            chars.next();
                            current.push(next_c);
                        } else {
                            break;
                        }
                    }
                    continue;
                } else if next == '{' || next == '}' || next == ';' || next == '\\' {
                    chars.next();
                    current.push(next);
                    continue;
                }
            }
            // Not a recognised escape — treat backslash as literal
            current.push(ch);
            continue;
        }

        if ch == 'Z' {
            let name_end = line[i..]
                .find(|c: char| !c.is_ascii_alphanumeric())
                .map_or(line.len(), |offset| i + offset);
            let name = &line[i..name_end];

            if line[name_end..].starts_with('{') {
                let rest = &line[i..];
                if let Some(end) = find_call_end(rest) {
                    if let Some(node) = parse_call(&rest[..end], registry) {
                        if !current.is_empty() {
                            segments.push(Node::StringLiteral(current.clone()));
                            current.clear();
                        }
                        segments.push(node);
                        while chars.peek().is_some_and(|&(j, _)| j < i + end) {
                            chars.next();
                        }
                        continue;
                    }
                }
            } else if registry
                .and_then(|reg| reg.get(&name[1..]))
                .is_some_and(|meta| meta.min_args == 0)
            {
                if !current.is_empty() {
                    segments.push(Node::StringLiteral(current.clone()));
                    current.clear();
                }
                segments.push(Node::FunctionCall {
                    name: name.to_string(),
                    args: Vec::new(),
                });
                while chars.peek().is_some_and(|&(j, _)| j < name_end) {
                    chars.next();
                }
                continue;
            }
        }
        current.push(ch);
    }

    if !current.is_empty() {
        segments.push(Node::StringLiteral(current));
    }

    segments
}

// finds the end index of a complete Z function call in a string
fn find_call_end(s: &str) -> Option<usize> {
    let brace_pos = s.find('{')?;
    // check it looks like Zname{
    let name_part = &s[1..brace_pos];
    if name_part.is_empty() || !name_part.chars().all(|c| c.is_alphanumeric()) {
        return None;
    }

    let mut depth = 0;
    let mut chars = s[brace_pos..].char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '\\' => {
                chars.next_if(|&(_, next)| is_escapable(next));
            }
            '{' => {
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(brace_pos + i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

pub fn parse_call(s: &str, registry: Option<&HashMap<String, FnMeta>>) -> Option<Node> {
    let s = s.trim();
    if !s.starts_with('Z') {
        return None;
    }

    let brace_pos = s.find('{')?;
    let fn_name = s[1..brace_pos].to_string();
    if fn_name.is_empty() {
        return None;
    }

    let args_str = extract_args(&s[brace_pos + 1..])?;
    let arg_nodes = split_args(&args_str)
        .into_iter()
        .map(|a| parse_arg(&a, registry))
        .collect();

    Some(Node::FunctionCall {
        name: fn_name,
        args: arg_nodes,
    })
}

fn parse_arg(s: &str, registry: Option<&HashMap<String, FnMeta>>) -> Node {
    let segments = parse_template(s, registry);
    if segments.len() == 1 {
        segments.into_iter().next().unwrap()
    } else if segments.is_empty() {
        Node::StringLiteral(s.to_string())
    } else {
        Node::Concat(segments)
    }
}

fn extract_args(s: &str) -> Option<String> {
    let mut depth = 1;
    let mut end = 0;
    let mut chars = s.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '\\' => {
                chars.next_if(|&(_, next)| is_escapable(next));
            }
            '{' => {
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = i;
                    break;
                }
            }
            _ => {}
        }
    }
    if depth == 0 {
        Some(s[..end].to_string())
    } else {
        None
    }
}

fn split_args(s: &str) -> Vec<String> {
    if s.is_empty() {
        return Vec::new();
    }
    let mut args = Vec::new();
    let mut current = String::new();
    let mut depth = 0;
    let mut chars = s.chars().peekable();

    while let Some(ch) = chars.next() {
        // Escape sequences inside arguments
        if ch == '\\' {
            if let Some(&next) = chars.peek() {
                if is_escapable(next) {
                    chars.next();
                    current.push(ch);
                    current.push(next);
                    continue;
                }
            }
            current.push(ch);
            continue;
        }
        match ch {
            '{' => {
                depth += 1;
                current.push(ch);
            }
            '}' => {
                depth -= 1;
                current.push(ch);
            }
            ';' if depth == 0 => {
                args.push(current.trim().to_string());
                current = String::new();
            }
            _ => {
                current.push(ch);
            }
        }
    }

    args.push(current.trim().to_string());
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> HashMap<String, FnMeta> {
        let mut registry = HashMap::new();
        crate::functions::register(&mut registry);
        registry
    }

    fn shape(node: &Node) -> String {
        match node {
            Node::StringLiteral(text) => format!("\"{text}\""),
            Node::FunctionCall { name, args } => {
                let args: Vec<String> = args.iter().map(shape).collect();
                format!("{}({})", name.trim_start_matches('Z'), args.join(", "))
            }
            Node::Concat(parts) => parts.iter().map(shape).collect::<Vec<_>>().join(" + "),
            #[allow(unreachable_patterns)]
            _ => "other".to_string(),
        }
    }

    fn parsed(line: &str) -> String {
        shape(&parse_line(line, Some(&registry())).expect("line should parse"))
    }

    #[test]
    fn registry_names_have_no_z_prefix() {
        let wrong: Vec<String> = registry()
            .into_keys()
            .filter(|name| name.starts_with('Z'))
            .collect();
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn plain_words_are_not_functions() {
        for line in [
            "I went shopping today",
            "What time is it",
            "Check your username",
        ] {
            assert_eq!(parsed(line), format!("\"{line}\""));
        }
    }

    #[test]
    fn functions_with_z_still_run() {
        assert_eq!(parsed("Pong! Zping ms"), "\"Pong! \" + ping() + \" ms\"");
        assert_eq!(
            parsed("Zreply{hi Zusername}"),
            "reply(\"hi \" + username())"
        );
        assert_eq!(parsed("ZuserLocale"), "userLocale()");
    }

    #[test]
    fn links_are_not_comments() {
        let line = "Go to https://zbrlang.tech now";
        assert_eq!(parsed(line), format!("\"{line}\""));
        assert_eq!(parsed("hello // note"), "\"hello\"");
    }

    #[test]
    fn non_english_text_is_kept() {
        for line in ["café", "नमस्ते", "😀 ok"] {
            assert_eq!(parsed(line), format!("\"{line}\""));
        }
        assert_eq!(
            parsed("Zreply{café} and more"),
            "reply(\"café\") + \" and more\""
        );
        assert_eq!(parsed("Zusernameलाई"), "username() + \"लाई\"");
    }

    #[test]
    fn escapes_work_inside_arguments() {
        assert_eq!(parsed(r"Zreply{\Zusername}"), "reply(\"Zusername\")");
        assert_eq!(parsed(r"Zreply{a \} b}"), "reply(\"a } b\")");
        assert_eq!(parsed(r"Zreply{a \{ b}"), "reply(\"a { b\")");
        assert_eq!(parsed(r"Zreply{a\;b}"), "reply(\"a;b\")");
        assert_eq!(parsed(r"Zreply{a\\b}"), r#"reply("a\b")"#);
        assert_eq!(parsed(r"Zreply{\d+}"), r#"reply("\d+")"#);
    }
}
