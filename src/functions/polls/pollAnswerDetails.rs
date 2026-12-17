use crate::context::{DiscordContext, FnOutput};
use serenity::model::channel::PollMediaEmoji;
use serenity::model::id::{AnswerId, ChannelId, MessageId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let mid_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "pollAnswerDetails",
                crate::error_messages::required(1, "pollID"),
            )
        }
    };
    let answer_str = match args.get(1) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "pollAnswerDetails",
                crate::error_messages::required(2, "answerID"),
            )
        }
    };
    let mid: u64 = match mid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "pollAnswerDetails",
                crate::error_messages::expected_snowflake(1, "pollID", &mid_str),
            )
        }
    };
    let answer_id: AnswerId = match answer_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "pollAnswerDetails",
                crate::error_messages::expected_snowflake(2, "answerID", &answer_str),
            )
        }
    };
    let cid_str = args
        .get(2)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ctx.channel_id.clone());
    let cid: u64 = match cid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "pollAnswerDetails",
                crate::error_messages::expected_snowflake(3, "channelID", &cid_str),
            )
        }
    };
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("pollAnswerDetails", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<ChannelId>(cid)
                .message(&http, crate::ids::new::<MessageId>(mid))
                .await
        })
    });

    let msg = match result {
        Ok(m) => m,
        Err(_) => {
            return FnOutput::error(
                "pollAnswerDetails",
                crate::error_messages::not_found("message", &mid_str),
            )
        }
    };
    let poll = match &msg.poll {
        Some(p) => p,
        None => return FnOutput::error("pollAnswerDetails", "message has no poll"),
    };
    let answer = match poll.answers.iter().find(|a| a.answer_id == answer_id) {
        Some(a) => a,
        None => {
            return FnOutput::error(
                "pollAnswerDetails",
                crate::error_messages::not_found("answer", &answer_str),
            )
        }
    };
    let count = poll
        .results
        .as_ref()
        .and_then(|r| r.answer_counts.iter().find(|c| c.id == answer_id))
        .map(|c| c.count)
        .unwrap_or(0);
    let emoji = match &answer.poll_media.emoji {
        Some(PollMediaEmoji::Name(name)) => name.clone(),
        Some(PollMediaEmoji::Id(id)) => id.to_string(),
        None => String::new(),
    };

    FnOutput::Text(
        serde_json::json!({
            "text": answer.poll_media.text.clone().unwrap_or_default(),
            "emoji": emoji,
            "count": count,
        })
        .to_string(),
    )
}
