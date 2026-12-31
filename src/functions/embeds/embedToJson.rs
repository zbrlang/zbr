use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::{parse_index, read_embed};
use serde_json::{json, Value};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let idx = match parse_index(args.get(0), "embedToJson") {
        Ok(i) => i,
        Err(e) => return e,
    };
    let value = read_embed(ctx, idx, |e| {
        let mut o = serde_json::Map::new();
        if let Some(v) = &e.title {
            o.insert("title".into(), json!(v));
        }
        if let Some(v) = &e.title_url {
            o.insert("url".into(), json!(v));
        }
        if let Some(v) = &e.description {
            o.insert("description".into(), json!(v));
        }
        if let Some(v) = e.color {
            o.insert("color".into(), json!(v));
        }
        if let Some(v) = &e.thumbnail {
            o.insert("thumbnail".into(), json!({"url": v}));
        }
        if let Some(v) = &e.image {
            o.insert("image".into(), json!({"url": v}));
        }
        if let Some(v) = &e.footer {
            let mut f = serde_json::Map::new();
            f.insert("text".into(), json!(v));
            if let Some(i) = &e.footer_icon {
                f.insert("icon_url".into(), json!(i));
            }
            o.insert("footer".into(), Value::Object(f));
        }
        if let Some(v) = &e.author {
            let mut a = serde_json::Map::new();
            a.insert("name".into(), json!(v));
            if let Some(i) = &e.author_icon {
                a.insert("icon_url".into(), json!(i));
            }
            if let Some(u) = &e.author_url {
                a.insert("url".into(), json!(u));
            }
            o.insert("author".into(), Value::Object(a));
        }
        if e.timestamp {
            o.insert("timestamp".into(), json!(true));
        }
        if !e.fields.is_empty() {
            o.insert(
                "fields".into(),
                Value::Array(
                    e.fields
                        .iter()
                        .map(|f| json!({"name": f.name, "value": f.value, "inline": f.inline}))
                        .collect(),
                ),
            );
        }
        Some(Value::Object(o))
    });
    FnOutput::Text(value.unwrap_or_else(|| json!({})).to_string())
}
