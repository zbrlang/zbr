use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::embeds::helpers::{parse_index, read_embed, with_embed};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let n = crate::tryf!("editField", int(&args, 0, "field", 1, 25)) as usize;
    let name = crate::tryf!("editField", text(&args, 1, "name"));
    let value = crate::tryf!("editField", text(&args, 2, "value"));
    if name.chars().count() > 256 || value.chars().count() > 1024 {
        return FnOutput::error(
            "editField",
            "a field name can be 256 characters and a value 1024",
        );
    }
    let inline = match args.get(3).map(|s| s.trim().to_lowercase()) {
        Some(s) if s == "true" => Some(true),
        Some(s) if s == "false" => Some(false),
        _ => None,
    };
    let idx = match parse_index(args.get(4), "editField") {
        Ok(i) => i,
        Err(e) => return e,
    };
    let count = read_embed(ctx, idx, |e| Some(e.fields.len())).unwrap_or(0);
    if n > count {
        return FnOutput::error(
            "editField",
            format!(
                "the embed has {} field{}, so field {} does not exist",
                count,
                if count == 1 { "" } else { "s" },
                n
            ),
        );
    }
    with_embed(ctx, idx, |e| {
        let field = &mut e.fields[n - 1];
        field.name = name;
        field.value = value;
        if let Some(i) = inline {
            field.inline = i;
        }
    });
    FnOutput::Empty
}
