use base64::prelude::*;
use minisign_verify::{PublicKey, Signature};
use std::{env, error::Error, fs, io::Read, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [installer, signature, version] = args.as_slice() else {
        return Err("Expected installer path, signature path and version".into());
    };
    let key = BASE64_STANDARD.decode(env::var("TAURI_UPDATER_PUBLIC_KEY")?.trim())?;
    let version = version.to_str().ok_or("Expected a UTF-8 version")?;
    let signature = BASE64_STANDARD.decode(fs::read_to_string(PathBuf::from(signature))?.trim())?;
    let key = PublicKey::decode(std::str::from_utf8(&key)?)?;
    let signature = Signature::decode(std::str::from_utf8(&signature)?)?;
    let mut verifier = key.verify_stream(&signature)?;
    let mut installer = fs::File::open(PathBuf::from(installer))?;
    let mut buffer = [0; 64 * 1024];
    loop {
        let count = installer.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        verifier.update(&buffer[..count]);
    }
    verifier.finalize()?;
    if signature
        .trusted_comment()
        .split('\t')
        .find_map(|field| field.strip_prefix("version:"))
        != Some(version)
    {
        return Err("The signed installer version does not match the release".into());
    }
    Ok(())
}
