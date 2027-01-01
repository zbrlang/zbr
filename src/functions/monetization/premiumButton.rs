use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let sku = crate::tryf!("premiumButton", snowflake(&args, 0, "skuID"));
    let new_row = flag(&args, 1);
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            ctx.components
                .lock()
                .await
                .buttons
                .push(crate::context::ButtonData {
                    custom_id: sku.to_string(),
                    label: String::new(),
                    style: "premium".to_string(),
                    disabled: false,
                    emoji: None,
                    new_row,
                });
        })
    });
    FnOutput::Empty
}
