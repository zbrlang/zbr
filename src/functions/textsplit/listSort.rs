use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let list = maybe(args, 0);
    let separator = sep(args, 1, ",");
    let order = sep(args, 2, "asc").to_lowercase();
    if order != "asc" && order != "desc" {
        return Err(crate::error_messages::expected_choice(
            3,
            "order",
            "asc, desc",
            &order,
        ));
    }
    let mut parts: Vec<&str> = items(&list, &separator);
    let numeric: Option<Vec<f64>> = parts
        .iter()
        .map(|s| s.trim().parse::<f64>().ok().filter(|v| v.is_finite()))
        .collect();
    if let Some(values) = numeric.filter(|v| !v.is_empty()) {
        let mut paired: Vec<(f64, &str)> = values.into_iter().zip(parts.iter().cloned()).collect();
        paired.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        parts = paired.into_iter().map(|(_, s)| s).collect();
    } else {
        parts.sort_by_key(|s| s.to_lowercase());
    }
    if order == "desc" {
        parts.reverse();
    }
    Ok(parts.join(&separator))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listSort", message),
    }
}
