use std::fs;
use std::path::Path;

pub const DEFAULT_TOKEN_FILE: &str = "gist-token.txt";

/// Load and trim token from file path
pub fn load_token<P: AsRef<Path>>(path: P) -> Result<String, String> {
    let p = path.as_ref();
    let data = fs::read_to_string(p)
        .map_err(|e| format!("reading token file \"{}\": {}", p.display(), e))?;
    let token = data.trim().to_string();
    if token.is_empty() {
        return Err(format!("token file \"{}\" is empty", p.display()));
    }
    Ok(token)
}
