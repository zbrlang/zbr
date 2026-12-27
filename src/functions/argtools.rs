use once_cell::sync::Lazy;
use regex::Regex;

pub fn text(args: &[String], i: usize, name: &str) -> Result<String, String> {
    match args.get(i) {
        Some(s) if !s.is_empty() => {
            let n = s.chars().count();
            if n > crate::functions::MAX_TEXT {
                return Err(crate::error_messages::too_long(
                    i + 1,
                    name,
                    crate::functions::MAX_TEXT,
                    n,
                ));
            }
            Ok(s.clone())
        }
        _ => Err(crate::error_messages::required(i + 1, name)),
    }
}

pub fn maybe(args: &[String], i: usize) -> String {
    args.get(i).cloned().unwrap_or_default()
}

pub fn int(args: &[String], i: usize, name: &str, min: i64, max: i64) -> Result<i64, String> {
    let raw = match args.get(i) {
        Some(s) if !s.trim().is_empty() => s.trim(),
        _ => return Err(crate::error_messages::required(i + 1, name)),
    };
    let value: i64 = raw
        .parse()
        .map_err(|_| crate::error_messages::expected_integer(i + 1, name, raw))?;
    if value < min || value > max {
        return Err(crate::error_messages::out_of_range(
            i + 1,
            name,
            min,
            max,
            value,
        ));
    }
    Ok(value)
}

pub fn int_or(
    args: &[String],
    i: usize,
    name: &str,
    min: i64,
    max: i64,
    default: i64,
) -> Result<i64, String> {
    match args.get(i) {
        Some(s) if !s.trim().is_empty() => int(args, i, name, min, max),
        _ => Ok(default),
    }
}

pub fn snowflake(args: &[String], i: usize, name: &str) -> Result<u64, String> {
    let raw = match args.get(i) {
        Some(s) if !s.trim().is_empty() => s.trim(),
        _ => return Err(crate::error_messages::required(i + 1, name)),
    };
    match raw.parse::<u64>() {
        Ok(v) if v > 0 => Ok(v),
        _ => Err(crate::error_messages::expected_snowflake(i + 1, name, raw)),
    }
}

pub fn sep(args: &[String], i: usize, default: &str) -> String {
    match args.get(i) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => default.to_string(),
    }
}

pub fn flag(args: &[String], i: usize) -> bool {
    args.get(i)
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn yes(value: bool) -> String {
    if value { "true" } else { "false" }.to_string()
}

pub fn fmt_num(value: f64) -> String {
    let rounded = (value * 1_000_000.0).round() / 1_000_000.0;
    if rounded == rounded.trunc() && rounded.abs() < 1e15 {
        format!("{}", rounded as i64)
    } else {
        format!("{}", rounded)
    }
}

pub fn items<'a>(list: &'a str, separator: &str) -> Vec<&'a str> {
    if list.is_empty() {
        Vec::new()
    } else {
        list.split(separator).collect()
    }
}

pub fn numbers(args: &[String], name: &str) -> Result<Vec<f64>, String> {
    let list = maybe(args, 0);
    let separator = sep(args, 1, ",");
    items(&list, &separator)
        .into_iter()
        .map(|item| {
            let trimmed = item.trim();
            match trimmed.parse::<f64>() {
                Ok(v) if v.is_finite() => Ok(v),
                _ => Err(crate::error_messages::expected_number(1, name, trimmed)),
            }
        })
        .collect()
}

static URL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r#"https?://[^\s<>"]+"#).unwrap());

pub fn urls(text: &str) -> Vec<String> {
    URL_RE
        .find_iter(text)
        .map(|m| {
            m.as_str()
                .trim_end_matches(|c: char| ".,;:!?)]}'".contains(c))
                .to_string()
        })
        .filter(|u| u.len() > 8)
        .collect()
}

pub fn remove_accents(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => out.push('a'),
            'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' | 'Ă' | 'Ą' => out.push('A'),
            'ç' | 'ć' | 'č' => out.push('c'),
            'Ç' | 'Ć' | 'Č' => out.push('C'),
            'ď' | 'đ' => out.push('d'),
            'Ď' | 'Đ' => out.push('D'),
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => out.push('e'),
            'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ę' | 'Ě' => out.push('E'),
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' => out.push('i'),
            'Ì' | 'Í' | 'Î' | 'Ï' | 'Ī' | 'İ' => out.push('I'),
            'ł' => out.push('l'),
            'Ł' => out.push('L'),
            'ñ' | 'ń' | 'ň' => out.push('n'),
            'Ñ' | 'Ń' | 'Ň' => out.push('N'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => out.push('o'),
            'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ő' => out.push('O'),
            'ř' => out.push('r'),
            'Ř' => out.push('R'),
            'ś' | 'š' | 'ş' => out.push('s'),
            'Ś' | 'Š' | 'Ş' => out.push('S'),
            'ť' | 'ţ' => out.push('t'),
            'Ť' | 'Ţ' => out.push('T'),
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => out.push('u'),
            'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ū' | 'Ů' | 'Ű' => out.push('U'),
            'ý' | 'ÿ' => out.push('y'),
            'Ý' | 'Ÿ' => out.push('Y'),
            'ź' | 'ż' | 'ž' => out.push('z'),
            'Ź' | 'Ż' | 'Ž' => out.push('Z'),
            'ß' => out.push_str("ss"),
            'æ' => out.push_str("ae"),
            'Æ' => out.push_str("AE"),
            'œ' => out.push_str("oe"),
            'Œ' => out.push_str("OE"),
            '\u{300}'..='\u{36f}' => {}
            _ => out.push(c),
        }
    }
    out
}

pub fn levenshtein(a: &[char], b: &[char]) -> usize {
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            current[j + 1] = (previous[j] + cost)
                .min(previous[j + 1] + 1)
                .min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

pub fn num(args: &[String], i: usize, name: &str) -> Result<f64, String> {
    let raw = match args.get(i) {
        Some(s) if !s.trim().is_empty() => s.trim(),
        _ => return Err(crate::error_messages::required(i + 1, name)),
    };
    match raw.parse::<f64>() {
        Ok(v) if v.is_finite() => Ok(v),
        _ => Err(crate::error_messages::expected_number(i + 1, name, raw)),
    }
}

pub fn nums_from(args: &[String], from: usize, name: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for (i, s) in args.iter().enumerate().skip(from) {
        if s.trim().is_empty() {
            continue;
        }
        out.push(num(args, i, name)?);
    }
    if out.is_empty() {
        return Err(crate::error_messages::required(from + 1, name));
    }
    Ok(out)
}

pub fn keys_from(args: &[String], from: usize) -> Vec<String> {
    args.iter()
        .skip(from)
        .filter(|s| !s.is_empty())
        .cloned()
        .collect()
}

pub fn show(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    }
}

#[macro_export]
macro_rules! tryf {
    ($name:expr, $e:expr) => {
        match $e {
            Ok(v) => v,
            Err(m) => return $crate::context::FnOutput::error($name, m),
        }
    };
}

pub fn tz_arg(
    args: &[String],
    i: usize,
    ctx: &crate::context::DiscordContext,
) -> Result<chrono_tz::Tz, String> {
    match args.get(i) {
        Some(s) if !s.trim().is_empty() => s.trim().parse::<chrono_tz::Tz>().map_err(|_| {
            format!(
                "unknown timezone \"{}\", use a name like Asia/Tokyo or UTC",
                s.trim()
            )
        }),
        _ => {
            let now = crate::functions::time::helpers::now(ctx);
            Ok(now.timezone())
        }
    }
}
