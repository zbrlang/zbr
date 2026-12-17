use crate::context::FnOutput;
use serde_json::Value;

pub const ACTION_ROW: u64 = 1;
pub const BUTTON: u64 = 2;
pub const STRING_SELECT: u64 = 3;
pub const USER_SELECT: u64 = 5;
pub const ROLE_SELECT: u64 = 6;
pub const MENTIONABLE_SELECT: u64 = 7;
pub const SECTION: u64 = 9;
pub const TEXT_DISPLAY: u64 = 10;
pub const THUMBNAIL: u64 = 11;
pub const MEDIA_GALLERY: u64 = 12;
pub const SEPARATOR: u64 = 14;
pub const CONTAINER: u64 = 17;

pub const MESSAGE_CHILDREN: &[u64] = &[
    CONTAINER,
    SECTION,
    TEXT_DISPLAY,
    MEDIA_GALLERY,
    SEPARATOR,
    ACTION_ROW,
];
pub const CONTAINER_CHILDREN: &[u64] =
    &[SECTION, TEXT_DISPLAY, MEDIA_GALLERY, SEPARATOR, ACTION_ROW];

pub fn kind_name(kind: u64) -> &'static str {
    match kind {
        ACTION_ROW => "ZactionRow",
        BUTTON => "ZbuttonV2",
        STRING_SELECT => "ZselectV2",
        USER_SELECT => "ZuserSelectV2",
        ROLE_SELECT => "ZroleSelectV2",
        MENTIONABLE_SELECT => "ZmentionableSelectV2",
        SECTION => "Zsection",
        TEXT_DISPLAY => "ZtextDisplay",
        THUMBNAIL => "ZthumbnailV2",
        MEDIA_GALLERY => "ZmediaGallery",
        SEPARATOR => "Zseparator",
        CONTAINER => "Zcontainer",
        _ => "an unknown component",
    }
}

pub fn component_arg(function: &str, position: usize, text: &str) -> Result<Value, FnOutput> {
    match serde_json::from_str::<Value>(text) {
        Ok(value) if value.get("type").and_then(Value::as_u64).is_some() => Ok(value),
        _ => Err(FnOutput::error(
            function,
            format!(
                "argument {} must be a component such as ZtextDisplay{{...}}, got '{}'",
                position, text
            ),
        )),
    }
}

pub fn children(
    function: &str,
    args: &[String],
    start: usize,
    allowed: &[u64],
) -> Result<Vec<Value>, FnOutput> {
    let mut result = Vec::new();
    for (index, text) in args.iter().enumerate().skip(start) {
        let value = component_arg(function, index + 1, text)?;
        let kind = value.get("type").and_then(Value::as_u64).unwrap_or(0);
        if !allowed.contains(&kind) {
            return Err(FnOutput::error(
                function,
                format!("argument {} cannot be {} here", index + 1, kind_name(kind)),
            ));
        }
        result.push(value);
    }
    if result.is_empty() {
        return Err(FnOutput::error(
            function,
            "at least one component is required",
        ));
    }
    Ok(result)
}

pub fn output(value: Value) -> FnOutput {
    FnOutput::Text(value.to_string())
}

pub fn spoiler_arg(
    function: &str,
    position: usize,
    arg: Option<&String>,
) -> Result<bool, FnOutput> {
    match arg.map(|s| s.as_str()) {
        None | Some("") => Ok(false),
        Some("true") => Ok(true),
        Some("false") => Ok(false),
        Some(other) => Err(FnOutput::error(
            function,
            crate::error_messages::expected_boolean(position, "spoiler", other),
        )),
    }
}

pub fn parse_children_and_store(
    function: &str,
    args: &[String],
    ctx: &crate::context::DiscordContext,
) -> FnOutput {
    let components = match children(function, args, 0, MESSAGE_CHILDREN) {
        Ok(c) => c,
        Err(e) => return e,
    };
    if let Err(e) = crate::v2::validate(&components) {
        return FnOutput::error(function, e);
    }

    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            *ctx.components_v2.lock().await = Some(components);
        })
    });

    FnOutput::Empty
}

pub fn emoji_value(emoji: &str) -> Option<Value> {
    if let Ok(id) = emoji.parse::<u64>() {
        Some(serde_json::json!({ "id": id.to_string() }))
    } else {
        emoji
            .chars()
            .next()
            .map(|c| serde_json::json!({ "name": c.to_string() }))
    }
}

pub fn select_base(
    function: &str,
    kind: u64,
    args: &[String],
) -> Result<serde_json::Map<String, Value>, FnOutput> {
    let custom_id = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return Err(FnOutput::error(
                function,
                crate::error_messages::required(1, "customID"),
            ))
        }
    };
    if custom_id.chars().count() > 100 {
        return Err(FnOutput::error(
            function,
            crate::error_messages::too_long(1, "customID", 100, custom_id.chars().count()),
        ));
    }
    let placeholder = args.get(1).filter(|s| !s.is_empty()).cloned();
    if let Some(p) = &placeholder {
        if p.chars().count() > 150 {
            return Err(FnOutput::error(
                function,
                crate::error_messages::too_long(2, "placeholder", 150, p.chars().count()),
            ));
        }
    }
    let min_values = number_arg(function, 3, "minValues", args.get(2), 1, 0, 25)?;
    let max_values = number_arg(function, 4, "maxValues", args.get(3), 1, 1, 25)?;
    if min_values > max_values {
        return Err(FnOutput::error(
            function,
            "minValues cannot be greater than maxValues",
        ));
    }
    let disabled = matches!(args.get(4).map(|s| s.as_str()), Some("true"));

    let mut select = serde_json::Map::new();
    select.insert("type".to_string(), serde_json::json!(kind));
    select.insert("custom_id".to_string(), Value::String(custom_id));
    if let Some(p) = placeholder {
        select.insert("placeholder".to_string(), Value::String(p));
    }
    select.insert("min_values".to_string(), serde_json::json!(min_values));
    select.insert("max_values".to_string(), serde_json::json!(max_values));
    select.insert("disabled".to_string(), Value::Bool(disabled));
    Ok(select)
}

fn number_arg(
    function: &str,
    position: usize,
    name: &str,
    arg: Option<&String>,
    default: i64,
    min: i64,
    max: i64,
) -> Result<i64, FnOutput> {
    match arg.map(|s| s.as_str()) {
        None | Some("") => Ok(default),
        Some(text) => match text.parse::<i64>() {
            Ok(n) if (min..=max).contains(&n) => Ok(n),
            Ok(n) => Err(FnOutput::error(
                function,
                crate::error_messages::out_of_range(position, name, min, max, n),
            )),
            Err(_) => Err(FnOutput::error(
                function,
                crate::error_messages::expected_integer(position, name, text),
            )),
        },
    }
}
