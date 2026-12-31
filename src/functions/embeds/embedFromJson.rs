use crate::context::Embed;
use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::embeds::helpers::{parse_index, with_embed};
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let raw = crate::tryf!("embedFromJson", text(&args, 0, "json"));
    let v: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            return FnOutput::error(
                "embedFromJson",
                crate::error_messages::action_failed_reason("parse JSON", &e.to_string()),
            )
        }
    };
    let o = match v.as_object() {
        Some(o) => o,
        None => return FnOutput::error("embedFromJson", "the JSON must be an object"),
    };
    let idx = match parse_index(args.get(1), "embedFromJson") {
        Ok(i) => i,
        Err(e) => return e,
    };
    let text_of = |v: Option<&Value>, max: usize, label: &str| -> Result<Option<String>, String> {
        match v {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => {
                if s.chars().count() > max {
                    Err(format!("{} can be at most {} characters", label, max))
                } else {
                    Ok(Some(s.clone()))
                }
            }
            Some(_) => Err(format!("{} must be text", label)),
        }
    };
    let mut e = Embed::default();
    let mut parse = || -> Result<(), String> {
        e.title = text_of(o.get("title"), 256, "title")?;
        e.title_url = text_of(o.get("url"), 2000, "url")?;
        e.description = text_of(o.get("description"), 4096, "description")?;
        e.color = match o.get("color") {
            None | Some(Value::Null) => None,
            Some(c) => Some(
                c.as_u64()
                    .filter(|n| *n <= 0xFFFFFF)
                    .ok_or_else(|| "color must be a whole number up to 16777215".to_string())?
                    as u32,
            ),
        };
        e.thumbnail = text_of(
            o.get("thumbnail").and_then(|t| t.get("url")),
            2000,
            "thumbnail url",
        )?;
        e.image = text_of(o.get("image").and_then(|t| t.get("url")), 2000, "image url")?;
        e.footer = text_of(
            o.get("footer").and_then(|t| t.get("text")),
            2048,
            "footer text",
        )?;
        e.footer_icon = text_of(
            o.get("footer").and_then(|t| t.get("icon_url")),
            2000,
            "footer icon",
        )?;
        e.author = text_of(
            o.get("author").and_then(|t| t.get("name")),
            256,
            "author name",
        )?;
        e.author_icon = text_of(
            o.get("author").and_then(|t| t.get("icon_url")),
            2000,
            "author icon",
        )?;
        e.author_url = text_of(
            o.get("author").and_then(|t| t.get("url")),
            2000,
            "author url",
        )?;
        e.timestamp = o
            .get("timestamp")
            .map(|t| !t.is_null() && t != &Value::Bool(false))
            .unwrap_or(false);
        if let Some(fields) = o.get("fields") {
            let list = fields
                .as_array()
                .ok_or_else(|| "fields must be a list".to_string())?;
            if list.len() > 25 {
                return Err("an embed can have at most 25 fields".to_string());
            }
            for f in list {
                let name = text_of(f.get("name"), 256, "field name")?
                    .ok_or_else(|| "every field needs a name".to_string())?;
                let value = text_of(f.get("value"), 1024, "field value")?
                    .ok_or_else(|| "every field needs a value".to_string())?;
                let inline = f.get("inline").and_then(|i| i.as_bool()).unwrap_or(false);
                e.fields.push(crate::context::EmbedField {
                    name,
                    value,
                    inline,
                });
            }
        }
        Ok(())
    };
    if let Err(message) = parse() {
        return FnOutput::error("embedFromJson", message);
    }
    with_embed(ctx, idx, |slot| *slot = e);
    FnOutput::Empty
}
