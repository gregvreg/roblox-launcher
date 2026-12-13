// Pas de fenêtre console au double-clic ; la ligne de commande se rattache à celle du terminal (voir main).
#![windows_subsystem = "windows"]

use std::{
    env, fs,
    path::{Path, PathBuf},
};

mod gui;
mod roblox;
mod update;

const USAGE: &str = "usage:
  roblox-launcher                     ouvre la fenêtre
  roblox-launcher list                liste les favoris
  roblox-launcher add <placeId> <nom> ajoute un favori (placeId ou lien roblox.com/games/...)
  roblox-launcher rm <nom|placeId>    retire un favori
  roblox-launcher <nom|placeId>       lance le jeu";

pub type Favs = Vec<(u64, String)>;

pub fn favs_path() -> Result<PathBuf, String> {
    let appdata = env::var("APPDATA").map_err(|_| "APPDATA introuvable")?;
    Ok(PathBuf::from(appdata).join("roblox-launcher").join("favorites.txt"))
}

// Format : une ligne "placeId<TAB>nom" par favori ; les lignes invalides sont ignorées.
fn parse(text: &str) -> Favs {
    // Le Bloc-notes et PowerShell peuvent ajouter un BOM UTF-8 qui casserait la 1re ligne.
    text.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|l| {
            let (id, name) = l.split_once('\t')?;
            Some((id.trim().parse().ok()?, name.trim().to_string()))
        })
        .collect()
}

fn serialize(favs: &Favs) -> String {
    favs.iter().map(|(id, n)| format!("{id}\t{n}\n")).collect()
}

pub fn load(path: &Path) -> Favs {
    parse(&fs::read_to_string(path).unwrap_or_default())
}

pub fn save(path: &Path, favs: &Favs) -> Result<(), String> {
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(path, serialize(favs)).map_err(|e| e.to_string())
}

// Accepte "2753915549" ou "https://www.roblox.com/games/2753915549/Blox-Fruits".
pub fn parse_place_id(s: &str) -> Option<u64> {
    s.trim().split('/').find_map(|p| p.parse().ok())
}

pub fn add(favs: &mut Favs, id: u64, name: &str) {
    let name = name.trim().replace(['\t', '\n', '\r'], " ");
    favs.retain(|(i, n)| *i != id && !n.eq_ignore_ascii_case(&name));
    favs.push((id, name));
}

fn find(favs: &Favs, query: &str) -> Option<u64> {
    query.parse().ok().or_else(|| {
        favs.iter()
            .find(|(_, n)| n.eq_ignore_ascii_case(query))
            .map(|(id, _)| *id)
    })
}

pub fn launch(place_id: u64) -> Result<(), String> {
    // Lance avec le compte connecté dans l'app Roblox.
    roblox::shell_open(&format!("roblox://experiences/start?placeId={place_id}"))
}

fn run(args: &[String]) -> Result<(), String> {
    let path = favs_path()?;
    let mut favs = load(&path);

    match args.first().map(String::as_str) {
        None => gui::run(path, favs),
        Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            Ok(())
        }
        Some("list") => {
            for (id, n) in &favs {
                println!("{id}\t{n}");
            }
            Ok(())
        }
        Some("add") => {
            let id = args.get(1).and_then(|s| parse_place_id(s)).ok_or(USAGE)?;
            let name = args[2..].join(" ");
            if name.trim().is_empty() {
                return Err(USAGE.into());
            }
            add(&mut favs, id, &name);
            save(&path, &favs)
        }
        Some("rm") => {
            let query = args[1..].join(" ");
            let id = find(&favs, &query).ok_or(format!("favori introuvable : {query}"))?;
            favs.retain(|(i, _)| *i != id);
            save(&path, &favs)
        }
        Some(_) => {
            let query = args.join(" ");
            launch(find(&favs, &query).ok_or(format!("favori introuvable : {query}"))?)
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if !args.is_empty() {
        // Sans ça, println!/eprintln! n'afficheraient rien quand on tape une commande dans un terminal.
        unsafe { windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS) };
    }
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_find() {
        let favs: Favs = vec![(920587237, "Adopt Me".into()), (2753915549, "Blox Fruits".into())];
        let parsed = parse(&(serialize(&favs) + "ligne cassée\nabc\tx\n"));
        assert_eq!(parsed, favs);
        assert_eq!(parse(&format!("\u{feff}{}", serialize(&favs))), favs);
        assert_eq!(find(&parsed, "blox fruits"), Some(2753915549));
        assert_eq!(find(&parsed, "123"), Some(123));
        assert_eq!(find(&parsed, "inconnu"), None);
    }

    #[test]
    fn place_id_from_link_and_add_dedup() {
        assert_eq!(parse_place_id(" 2753915549 "), Some(2753915549));
        assert_eq!(parse_place_id("https://www.roblox.com/games/2753915549/Blox-Fruits"), Some(2753915549));
        assert_eq!(parse_place_id("pas un id"), None);
        let mut favs: Favs = vec![(1, "A".into())];
        add(&mut favs, 1, "B\tC");
        assert_eq!(favs, vec![(1, "B C".to_string())]);
    }
}
