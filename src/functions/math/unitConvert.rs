use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    const UNITS: [(&str, &str, f64); 41] = [
        ("mm", "length", 0.001),
        ("cm", "length", 0.01),
        ("m", "length", 1.0),
        ("km", "length", 1000.0),
        ("in", "length", 0.0254),
        ("ft", "length", 0.3048),
        ("yd", "length", 0.9144),
        ("mi", "length", 1609.344),
        ("mg", "mass", 0.000001),
        ("g", "mass", 0.001),
        ("kg", "mass", 1.0),
        ("t", "mass", 1000.0),
        ("oz", "mass", 0.028349523125),
        ("lb", "mass", 0.45359237),
        ("ml", "volume", 0.001),
        ("l", "volume", 1.0),
        ("gal", "volume", 3.785411784),
        ("qt", "volume", 0.946352946),
        ("pt", "volume", 0.473176473),
        ("cup", "volume", 0.2365882365),
        ("floz", "volume", 0.0295735295625),
        ("ms", "time", 0.001),
        ("s", "time", 1.0),
        ("min", "time", 60.0),
        ("h", "time", 3600.0),
        ("d", "time", 86400.0),
        ("week", "time", 604800.0),
        ("mps", "speed", 1.0),
        ("kph", "speed", 0.277777777778),
        ("mph", "speed", 0.44704),
        ("knot", "speed", 0.514444444444),
        ("b", "data", 1.0),
        ("kb", "data", 1000.0),
        ("mb", "data", 1e6),
        ("gb", "data", 1e9),
        ("tb", "data", 1e12),
        ("kib", "data", 1024.0),
        ("mib", "data", 1048576.0),
        ("gib", "data", 1073741824.0),
        ("tib", "data", 1099511627776.0),
        ("pib", "data", 1125899906842624.0),
    ];
    let value = num(args, 0, "value")?;
    let from = text(args, 1, "from")?.to_lowercase();
    let to = text(args, 2, "to")?.to_lowercase();
    let temps = ["c", "f", "k"];
    if temps.contains(&from.as_str()) || temps.contains(&to.as_str()) {
        if !(temps.contains(&from.as_str()) && temps.contains(&to.as_str())) {
            return Err(format!("cannot convert {} to {}", from, to));
        }
        let celsius = match from.as_str() {
            "c" => value,
            "f" => (value - 32.0) * 5.0 / 9.0,
            _ => value - 273.15,
        };
        return Ok(fmt_num(match to.as_str() {
            "c" => celsius,
            "f" => celsius * 9.0 / 5.0 + 32.0,
            _ => celsius + 273.15,
        }));
    }
    let a = UNITS
        .iter()
        .find(|u| u.0 == from)
        .ok_or_else(|| format!("unknown unit \"{}\"", from))?;
    let b = UNITS
        .iter()
        .find(|u| u.0 == to)
        .ok_or_else(|| format!("unknown unit \"{}\"", to))?;
    if a.1 != b.1 {
        return Err(format!(
            "cannot convert {} ({}) to {} ({})",
            from, a.1, to, b.1
        ));
    }
    Ok(fmt_num(value * a.2 / b.2))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("unitConvert", message),
    }
}
