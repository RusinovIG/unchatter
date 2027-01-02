//! Verify the package with the same public key as the installed app before publication.
use base64::{Engine, engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey, Signature};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(env::args_os().nth(1).ok_or("Expected package directory")?);
    let version = env::var("APP_VERSION")?.parse::<semver::Version>()?;
    let repo = env::var("GITHUB_REPOSITORY")?;
    let key = env::var("UNCHATTER_UPDATE_PUBLIC_KEY")?;
    let key = PublicKey::decode(&String::from_utf8(STANDARD.decode(key.trim())?)?)?;
    let signature = fs::read_to_string(dir.join("Unchatter.app.tar.gz.sig"))?;
    let signed = Signature::decode(&String::from_utf8(STANDARD.decode(signature.trim())?)?)?;
    key.verify(&fs::read(dir.join("Unchatter.app.tar.gz"))?, &signed, true)?;
    let expected = format!("version:{version}");
    if !signed
        .trusted_comment()
        .split('\t')
        .any(|field| field == expected)
    {
        return Err("The signed version must match the release tag".into());
    }
    let package = serde_json::json!({
        "url":format!("https://github.com/{repo}/releases/download/v{version}/Unchatter.app.tar.gz"),
        "signature":signature.trim()
    });
    let manifest = serde_json::json!({
        "version":version.to_string(),
        "platforms":{"darwin-aarch64":package,"darwin-x86_64":package}
    });
    fs::write(
        dir.join("latest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(())
}
