use serde_json::{json, Value};
use serenity::builder::CreateAllowedMentions;
use serenity::http::{Http, LightMethod, Request, Route};
use serenity::model::id::{ChannelId, InteractionId, MessageId};

pub const IS_COMPONENTS_V2: u64 = 1 << 15;
pub const EPHEMERAL: u64 = 1 << 6;

const MAX_COMPONENTS: usize = 40;
const MAX_TEXT: usize = 4000;

fn count(component: &Value, components: &mut usize, text: &mut usize) {
    *components += 1;
    if let Some(content) = component.get("content").and_then(Value::as_str) {
        *text += content.chars().count();
    }
    if let Some(children) = component.get("components").and_then(Value::as_array) {
        for child in children {
            count(child, components, text);
        }
    }
    if let Some(accessory) = component.get("accessory") {
        count(accessory, components, text);
    }
}

pub fn validate(components: &[Value]) -> Result<(), String> {
    let mut total = 0;
    let mut text = 0;
    for component in components {
        count(component, &mut total, &mut text);
    }
    if total > MAX_COMPONENTS {
        return Err(format!(
            "a message can have at most {} components, got {}",
            MAX_COMPONENTS, total
        ));
    }
    if text > MAX_TEXT {
        return Err(format!(
            "a message can have at most {} characters of text, got {}",
            MAX_TEXT, text
        ));
    }
    Ok(())
}

pub fn payload(
    components: &[Value],
    ephemeral: bool,
    allowed_users: &Option<Vec<String>>,
    allowed_roles: &Option<Vec<String>>,
) -> Value {
    let mut flags = IS_COMPONENTS_V2;
    if ephemeral {
        flags |= EPHEMERAL;
    }
    let mut body = json!({ "flags": flags, "components": components });

    if allowed_users.is_some() || allowed_roles.is_some() {
        let mut allowed = CreateAllowedMentions::new();
        if let Some(users) = allowed_users {
            allowed = allowed.users(
                users
                    .iter()
                    .filter_map(|id| id.parse::<u64>().ok())
                    .collect::<Vec<u64>>(),
            );
        }
        if let Some(roles) = allowed_roles {
            allowed = allowed.roles(
                roles
                    .iter()
                    .filter_map(|id| id.parse::<u64>().ok())
                    .collect::<Vec<u64>>(),
            );
        }
        if let Ok(value) = serde_json::to_value(allowed) {
            body["allowed_mentions"] = value;
        }
    }

    body
}

pub async fn send_message(
    http: &Http,
    channel_id: ChannelId,
    body: &Value,
) -> Result<String, String> {
    let bytes = serde_json::to_vec(body).map_err(|e| e.to_string())?;
    let request =
        Request::new(Route::ChannelMessages { channel_id }, LightMethod::Post).body(Some(bytes));
    let sent: Value = http.fire(request).await.map_err(|e| e.to_string())?;
    Ok(sent
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string())
}

pub async fn edit_message(
    http: &Http,
    channel_id: ChannelId,
    message_id: MessageId,
    body: &Value,
) -> Result<(), String> {
    let bytes = serde_json::to_vec(body).map_err(|e| e.to_string())?;
    let request = Request::new(
        Route::ChannelMessage {
            channel_id,
            message_id,
        },
        LightMethod::Patch,
    )
    .body(Some(bytes));
    http.request(request).await.map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn respond(
    http: &Http,
    interaction_id: InteractionId,
    token: &str,
    update_message: bool,
    body: &Value,
) -> Result<(), String> {
    let kind = if update_message { 7 } else { 4 };
    let response = json!({ "type": kind, "data": body });
    http.create_interaction_response(interaction_id, token, &response, Vec::new())
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_nested_components() {
        let message = vec![json!({"type": 17, "components": [
            {"type": 9, "components": [{"type": 10, "content": "hi"}], "accessory": {"type": 11}},
            {"type": 14}
        ]})];
        assert!(validate(&message).is_ok());
        let many: Vec<Value> = (0..41).map(|_| json!({"type": 14})).collect();
        assert!(validate(&many).is_err());
        let long = vec![json!({"type": 10, "content": "a".repeat(4001)})];
        assert!(validate(&long).is_err());
    }

    #[test]
    fn payload_sets_the_v2_flag() {
        let body = payload(
            &[json!({"type": 10, "content": "x"})],
            true,
            &Some(vec![]),
            &None,
        );
        assert_eq!(
            body["flags"].as_u64().unwrap(),
            IS_COMPONENTS_V2 | EPHEMERAL
        );
        assert!(body.get("allowed_mentions").is_some());
        assert!(payload(&[], false, &None, &None)
            .get("allowed_mentions")
            .is_none());
    }
}

#[cfg(test)]
mod serenity_limits {
    use serenity::model::channel::Message;

    fn message(components: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": "1", "channel_id": "2", "content": "", "timestamp": "2026-01-01T00:00:00.000000+00:00",
            "edited_timestamp": null, "tts": false, "mention_everyone": false, "mentions": [], "mention_roles": [],
            "attachments": [], "embeds": [], "pinned": false, "type": 0, "flags": 32768,
            "author": {"id": "3", "username": "bot", "discriminator": "0", "avatar": null},
            "components": components
        })
    }

    #[test]
    fn messages_with_v2_components_can_be_read() {
        let button = serde_json::json!({"type":2,"id":3,"style":1,"label":"a","custom_id":"a"});
        let layouts = [
            serde_json::json!([{"type":17,"id":1,"components":[{"type":10,"id":2,"content":"x"}]}]),
            serde_json::json!([{"type":17,"id":1,"components":[{"type":1,"id":2,"components":[button.clone()]}]}]),
            serde_json::json!([{"type":9,"id":1,"components":[{"type":10,"id":2,"content":"x"}],"accessory":button.clone()}]),
            serde_json::json!([{"type":10,"id":1,"content":"x"},{"type":1,"id":2,"components":[button]}]),
        ];
        for components in layouts {
            let parsed = serde_json::from_value::<Message>(message(components.clone()));
            assert!(parsed.is_ok(), "{components}: {:?}", parsed.err());
        }
    }
}
