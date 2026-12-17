use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    super::helpers::parse_children_and_store("messageV2", &args, ctx)
}
