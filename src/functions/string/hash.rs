use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use md5::Md5;
use sha2::{Digest, Sha256, Sha384, Sha512};

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let alg = text(args, 0, "algorithm")?.to_lowercase();
    let t = text(args, 1, "text")?;
    let key = maybe(args, 2);
    if !["md5", "sha256", "sha384", "sha512"].contains(&alg.as_str()) {
        return Err(crate::error_messages::expected_choice(
            1,
            "algorithm",
            "md5, sha256, sha384, sha512",
            &alg,
        ));
    }
    let digest = |data: &[u8]| -> Vec<u8> {
        match alg.as_str() {
            "md5" => Md5::digest(data).to_vec(),
            "sha256" => Sha256::digest(data).to_vec(),
            "sha384" => Sha384::digest(data).to_vec(),
            _ => Sha512::digest(data).to_vec(),
        }
    };
    let out = if key.is_empty() {
        digest(t.as_bytes())
    } else {
        let block = if alg == "sha384" || alg == "sha512" {
            128
        } else {
            64
        };
        let mut k = key.as_bytes().to_vec();
        if k.len() > block {
            k = digest(&k);
        }
        k.resize(block, 0);
        let mut inner: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
        inner.extend_from_slice(t.as_bytes());
        let inner_hash = digest(&inner);
        let mut outer: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
        outer.extend_from_slice(&inner_hash);
        digest(&outer)
    };
    Ok(out.iter().map(|b| format!("{:02x}", b)).collect())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("hash", message),
    }
}
