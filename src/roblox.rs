// Tout ce qui parle à Windows ou à Roblox : ouverture des liens, multi-instance, comptes chiffrés, tickets.
use std::{
    fs::{self, File, OpenOptions},
    os::windows::fs::OpenOptionsExt,
    path::Path,
    ptr::{null, null_mut},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, LocalFree, ERROR_ALREADY_EXISTS, HANDLE},
    Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB},
    System::Threading::CreateMutexW,
    UI::Shell::ShellExecuteW,
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Ouvre un lien roblox:// ou roblox-player: avec le Roblox Player installé.
pub fn shell_open(uri: &str) -> Result<(), String> {
    let (op, file) = (wide("open"), wide(uri));
    let r = unsafe { ShellExecuteW(null_mut(), op.as_ptr(), file.as_ptr(), null(), null(), 1) };
    if r as isize > 32 { Ok(()) } else { Err("impossible d'ouvrir Roblox (il est installé ?)".into()) }
}

// ---------- Multi-instance ----------

/// Tant que cet objet vit, Roblox ne peut pas prendre son verrou « une seule instance ».
pub struct MultiInstance {
    mutexes: Vec<HANDLE>,
    _cookie_lock: Option<File>,
}

impl MultiInstance {
    pub fn enable() -> Result<Self, String> {
        let mut me = MultiInstance { mutexes: Vec::new(), _cookie_lock: None };
        // "singletonMutex" = nom actuel, "singletonEvent" = ancien nom (MultiRoblox) ; on prend les deux.
        for name in ["ROBLOX_singletonMutex", "ROBLOX_singletonEvent"] {
            let h = unsafe { CreateMutexW(null(), 1, wide(name).as_ptr()) };
            let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
            if h.is_null() {
                return Err("impossible de créer le verrou Windows".into());
            }
            me.mutexes.push(h);
            if existed {
                return Err("Ferme d'abord tous les Roblox ouverts, puis réactive le multi-instance.".into());
            }
        }
        // Bloque RobloxCookies.dat : sinon les clients s'écrasent le cookie entre eux (erreur 773).
        me._cookie_lock = std::env::var("LOCALAPPDATA").ok().and_then(|d| {
            OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(Path::new(&d).join(r"Roblox\LocalStorage\RobloxCookies.dat"))
                .ok()
        });
        Ok(me)
    }
}

impl Drop for MultiInstance {
    fn drop(&mut self) {
        for &h in &self.mutexes {
            unsafe { CloseHandle(h) };
        }
    }
}

// ---------- Comptes (cookie chiffré avec DPAPI : lisible seulement par ce compte Windows) ----------

pub type Accounts = Vec<(String, Vec<u8>)>;

fn dpapi(data: &[u8], encrypt: bool) -> Result<Vec<u8>, String> {
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    let ok = unsafe {
        if encrypt {
            CryptProtectData(&input, null(), null(), null(), null(), 0, &mut out)
        } else {
            CryptUnprotectData(&input, null_mut(), null(), null(), null(), 0, &mut out)
        }
    };
    if ok == 0 {
        return Err("chiffrement Windows (DPAPI) impossible".into());
    }
    let v = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
    unsafe { LocalFree(out.pbData as _) };
    Ok(v)
}

pub fn encrypt_cookie(cookie: &str) -> Result<Vec<u8>, String> {
    let cookie = cookie.trim().trim_start_matches(".ROBLOSECURITY=");
    if cookie.is_empty() || cookie.contains(['\r', '\n', ';']) {
        return Err("cookie invalide : colle seulement la valeur de .ROBLOSECURITY".into());
    }
    dpapi(cookie.as_bytes(), true)
}

fn to_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn from_hex(s: &str) -> Option<Vec<u8>> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

// Format : une ligne "nom<TAB>cookie chiffré en hex" par compte.
pub fn load_accounts(path: &Path) -> Accounts {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (name, blob) = l.split_once('\t')?;
            Some((name.to_string(), from_hex(blob.trim())?))
        })
        .collect()
}

pub fn save_accounts(path: &Path, accounts: &Accounts) -> Result<(), String> {
    let text: String = accounts.iter().map(|(n, b)| format!("{n}\t{}\n", to_hex(b))).collect();
    fs::write(path, text).map_err(|e| e.to_string())
}

// ---------- Lancement avec un compte précis ----------

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn player_uri(ticket: &str, place_id: u64, launch_time: u128, tracker: u64) -> String {
    let place_launcher = format!(
        "https://assetgame.roblox.com/game/PlaceLauncher.ashx?request=RequestGame&browserTrackerId={tracker}&placeId={place_id}&isPlayTogetherGame=false"
    );
    format!(
        "roblox-player:1+launchmode:play+gameinfo:{ticket}+launchtime:{launch_time}+placelauncherurl:{}+browsertrackerid:{tracker}+robloxLocale:en_us+gameLocale:en_us+channel:+LaunchExp:InApp",
        urlencode(&place_launcher)
    )
}

/// Demande à Roblox un ticket de connexion pour ce compte, puis lance le jeu avec.
// shortcut: requête HTTP bloquante sur le thread de la fenêtre (gel < 1 s), passer sur un thread si c'est gênant.
pub fn launch_as(encrypted_cookie: &[u8], place_id: u64) -> Result<(), String> {
    let cookie = String::from_utf8(dpapi(encrypted_cookie, false)?).map_err(|_| "cookie illisible")?;
    let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
    let referer = format!("https://www.roblox.com/games/{place_id}");
    let post = |csrf: Option<&str>| {
        let mut req = agent
            .post("https://auth.roblox.com/v1/authentication-ticket/")
            .header("Cookie", &format!(".ROBLOSECURITY={cookie}"))
            .header("Referer", &referer);
        if let Some(t) = csrf {
            req = req.header("X-CSRF-TOKEN", t);
        }
        req.send_empty().map_err(|e| format!("réseau : {e}"))
    };
    let header = |r: &ureq::http::Response<ureq::Body>, name: &str| {
        r.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string)
    };

    // 1re requête : Roblox répond 403 avec un jeton anti-CSRF ; 2e requête : le ticket.
    let first = post(None)?;
    let csrf = header(&first, "x-csrf-token")
        .ok_or_else(|| format!("Roblox refuse ce cookie (HTTP {}) : il est peut-être expiré.", first.status()))?;
    let second = post(Some(&csrf))?;
    let ticket = header(&second, "rbx-authentication-ticket")
        .ok_or_else(|| format!("Roblox n'a pas donné de ticket (HTTP {}).", second.status()))?;
    if !ticket.bytes().all(|b| b.is_ascii_graphic() && b != b'+') {
        return Err("ticket Roblox inattendu".into());
    }

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let tracker = 100_000_000_000 + (now.as_nanos() % 900_000_000_000) as u64;
    shell_open(&player_uri(&ticket, place_id, now.as_millis(), tracker))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_hex_roundtrip() {
        let blob = encrypt_cookie(" .ROBLOSECURITY=abc_123 ").unwrap();
        assert_ne!(blob, b"abc_123");
        assert_eq!(dpapi(&from_hex(&to_hex(&blob)).unwrap(), false).unwrap(), b"abc_123");
        assert!(encrypt_cookie("a;b").is_err());
        assert_eq!(from_hex("zz"), None);
    }

    #[test]
    fn uri_is_encoded() {
        let u = player_uri("TICKET", 42, 1000, 123456789012);
        assert!(u.starts_with("roblox-player:1+launchmode:play+gameinfo:TICKET+launchtime:1000+placelauncherurl:https%3A%2F%2F"));
        assert!(u.contains("placeId%3D42%26"));
        assert!(!u["roblox-player:".len()..].contains(['?', '&', '/']));
    }
}
