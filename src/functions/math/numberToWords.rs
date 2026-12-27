use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    const ONES: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 10] = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    const SCALES: [&str; 7] = [
        "",
        "thousand",
        "million",
        "billion",
        "trillion",
        "quadrillion",
        "quintillion",
    ];
    fn below_thousand(n: u64) -> String {
        let mut parts: Vec<String> = Vec::new();
        if n >= 100 {
            parts.push(format!("{} hundred", ONES[(n / 100) as usize]));
        }
        let rest = n % 100;
        if rest >= 20 {
            let tens = TENS[(rest / 10) as usize];
            if rest % 10 == 0 {
                parts.push(tens.to_string());
            } else {
                parts.push(format!("{}-{}", tens, ONES[(rest % 10) as usize]));
            }
        } else if rest > 0 {
            parts.push(ONES[rest as usize].to_string());
        }
        parts.join(" ")
    }
    let v = int(args, 0, "number", i64::MIN + 1, i64::MAX)?;
    if v == 0 {
        return Ok("zero".to_string());
    }
    let mut n = v.unsigned_abs();
    let mut groups: Vec<String> = Vec::new();
    let mut scale = 0;
    while n > 0 {
        let chunk = n % 1000;
        if chunk > 0 {
            let words = below_thousand(chunk);
            groups.push(if scale > 0 {
                format!("{} {}", words, SCALES[scale])
            } else {
                words
            });
        }
        n /= 1000;
        scale += 1;
    }
    groups.reverse();
    let body = groups.join(" ");
    Ok(if v < 0 {
        format!("minus {}", body)
    } else {
        body
    })
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("numberToWords", message),
    }
}
