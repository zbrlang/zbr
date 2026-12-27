use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    fn test(item: &Value, field: &str, op: &str, wanted: &str) -> bool {
        let have = match item.get(field) {
            Some(v) if !v.is_null() => show(v),
            _ => return false,
        };
        if op == "contains" {
            return have.to_lowercase().contains(&wanted.to_lowercase());
        }
        let ordering = match (have.trim().parse::<f64>(), wanted.trim().parse::<f64>()) {
            (Ok(a), Ok(b)) => a.partial_cmp(&b),
            _ => Some(have.as_str().cmp(wanted)),
        };
        match (op, ordering) {
            ("==", Some(o)) => o == std::cmp::Ordering::Equal,
            ("!=", Some(o)) => o != std::cmp::Ordering::Equal,
            (">", Some(o)) => o == std::cmp::Ordering::Greater,
            ("<", Some(o)) => o == std::cmp::Ordering::Less,
            (">=", Some(o)) => o != std::cmp::Ordering::Less,
            ("<=", Some(o)) => o != std::cmp::Ordering::Greater,
            _ => false,
        }
    }
    let field = crate::tryf!("jsonArrayFilter", text(&args, 0, "field"));
    let op = crate::tryf!("jsonArrayFilter", text(&args, 1, "operator"));
    if !["==", "!=", ">", "<", ">=", "<=", "contains"].contains(&op.as_str()) {
        return FnOutput::error(
            "jsonArrayFilter",
            crate::error_messages::expected_choice(
                2,
                "operator",
                "==, !=, >, <, >=, <=, contains",
                &op,
            ),
        );
    }
    let wanted = maybe(&args, 2);
    let keys = keys_from(&args, 3);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayFilter", crate::error_messages::required(4, "key"));
    }
    with_array("jsonArrayFilter", ctx, &keys, |arr| {
        let out: Vec<Value> = arr
            .iter()
            .filter(|item| test(item, &field, &op, &wanted))
            .cloned()
            .collect();
        FnOutput::Text(Value::Array(out).to_string())
    })
}
