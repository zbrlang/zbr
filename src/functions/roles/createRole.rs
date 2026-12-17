use crate::context::{DiscordContext, FnOutput};
use serenity::builder::EditRole;
use serenity::model::id::GuildId;

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    if name.is_empty() {
        return FnOutput::error("createRole", crate::error_messages::required(1, "name"));
    }

    let color_str = args
        .get(1)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let hoisted_str = args
        .get(2)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| "false".to_string());
    let mentionable_str = args
        .get(3)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| "false".to_string());

    let mut builder = EditRole::new().name(name);

    if !color_str.is_empty() && color_str != "#000000" {
        let hex = color_str.trim_start_matches('#');
        let c = match u32::from_str_radix(hex, 16) {
            Ok(v) => v,
            Err(_) => {
                return FnOutput::error(
                    "createRole",
                    crate::error_messages::expected_hex_color(2, "color", &color_str),
                )
            }
        };
        builder = builder.colour(c as u32);
    }

    if hoisted_str != "false" {
        if hoisted_str == "true" {
            builder = builder.hoist(true);
        } else {
            return FnOutput::error(
                "createRole",
                crate::error_messages::expected_boolean(3, "hoisted", &hoisted_str),
            );
        }
    }

    if mentionable_str != "false" {
        if mentionable_str == "true" {
            builder = builder.mentionable(true);
        } else {
            return FnOutput::error(
                "createRole",
                crate::error_messages::expected_boolean(4, "mentionable", &mentionable_str),
            );
        }
    }

    let gid: u64 = match ctx.guild_id.parse() {
        Ok(id) => id,
        Err(_) => return FnOutput::error("createRole", crate::error_messages::not_in_guild()),
    };

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("createRole", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<GuildId>(gid)
                .create_role(&http, builder)
                .await
        })
    });

    match result {
        Ok(_) => FnOutput::Empty,
        Err(_) => FnOutput::error(
            "createRole",
            crate::error_messages::action_failed("create role"),
        ),
    }
}
