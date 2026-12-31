use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    use rand::seq::SliceRandom;
    use rand::Rng;
    let len = int_or(args, 0, "length", 4, 128, 16)? as usize;
    let symbols = args
        .get(1)
        .map(|s| !s.trim().eq_ignore_ascii_case("false"))
        .unwrap_or(true);
    let mut sets: Vec<&[u8]> = vec![
        b"abcdefghijklmnopqrstuvwxyz",
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        b"0123456789",
    ];
    if symbols {
        sets.push(b"!@#$%^&*()-_=+?");
    }
    let all: Vec<u8> = sets.iter().flat_map(|s| s.iter().cloned()).collect();
    let mut rng = rand::thread_rng();
    let mut chars: Vec<u8> = sets.iter().map(|s| s[rng.gen_range(0..s.len())]).collect();
    while chars.len() < len {
        chars.push(all[rng.gen_range(0..all.len())]);
    }
    chars.shuffle(&mut rng);
    Ok(chars.into_iter().map(|b| b as char).collect())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("randomPassword", message),
    }
}
