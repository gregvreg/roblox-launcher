// Mise à jour : lit la dernière release GitHub, télécharge l'installateur et le lance.
use std::process::Command;

const REPO: &str = "gregvreg/roblox-launcher";
/// Nom fixe de l'installateur dans chaque release (voir .github/workflows/release.yml).
const SETUP: &str = "roblox-launcher-setup.exe";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

fn agent(redirects: u32) -> ureq::Agent {
    ureq::Agent::config_builder().max_redirects(redirects).http_status_as_error(false).build().into()
}

fn version(tag: &str) -> Option<(u64, u64, u64)> {
    let mut it = tag.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok());
    Some((it.next()??, it.next()??, it.next()??))
}

/// `Some(tag)` si la dernière release est plus récente que cette version.
pub fn check() -> Result<Option<String>, String> {
    // github.com/.../releases/latest redirige vers .../releases/tag/vX.Y.Z : pas besoin d'API ni de JSON.
    let r = agent(0)
        .get(&format!("https://github.com/{REPO}/releases/latest"))
        .call()
        .map_err(|e| format!("réseau : {e}"))?;
    let tag = r
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .and_then(|l| l.rsplit_once("/tag/"))
        .map(|(_, t)| t.to_string())
        .ok_or("Aucune release publique trouvée sur GitHub.")?;
    Ok(newer(&tag, CURRENT).then_some(tag))
}

fn newer(tag: &str, current: &str) -> bool {
    matches!((version(tag), version(current)), (Some(a), Some(b)) if a > b)
}

/// Télécharge l'installateur de `tag` et le lance en mode silencieux (il relance l'app à la fin).
pub fn install(tag: &str) -> Result<(), String> {
    if version(tag).is_none() {
        return Err(format!("version inattendue : {tag}"));
    }
    let mut r = agent(10)
        .get(&format!("https://github.com/{REPO}/releases/download/{tag}/{SETUP}"))
        .call()
        .map_err(|e| format!("réseau : {e}"))?;
    if !r.status().is_success() {
        return Err(format!("téléchargement impossible (HTTP {})", r.status()));
    }
    let bytes = r.body_mut().with_config().limit(200 << 20).read_to_vec().map_err(|e| e.to_string())?;
    let path = std::env::temp_dir().join(SETUP);
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Command::new(&path)
        .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART"])
        .spawn()
        .map_err(|e| format!("impossible de lancer l'installateur : {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(newer("v0.4.1", "0.4.0"));
        assert!(newer("v1.0.0", "0.9.9"));
        assert!(!newer("v0.4.0", "0.4.0"));
        assert!(!newer("v0.3.9", "0.4.0"));
        assert!(!newer("latest", "0.4.0"));
        assert_eq!(version("v0.10.2"), Some((0, 10, 2)));
    }
}
