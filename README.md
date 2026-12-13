# Roblox Launcher (Rust)

Petit launcher Windows pour Roblox : favoris, multi-instance et choix du compte.

## Fonctions

- **Favoris** : ajoute un jeu par ID ou lien `roblox.com/games/...`, puis clique sur **Jouer**.
- **Multi-instance** : coche la case *avant* d'ouvrir Roblox et garde le launcher ouvert.
- **Comptes** : colle le cookie `.ROBLOSECURITY` d'un compte. Il est chiffré avec ta session Windows (DPAPI) et n'est envoyé qu'à `auth.roblox.com` pour obtenir un ticket de connexion.

> ⚠️ Le cookie `.ROBLOSECURITY` donne un accès complet au compte. Ne le partage jamais.

## Compiler

Il faut Rust (toolchain `msvc`) et les Visual Studio Build Tools (C++).

```powershell
cargo test
cargo build --release
.\target\release\roblox-launcher.exe
```

## Ligne de commande

```
roblox-launcher                     ouvre la fenêtre
roblox-launcher list                liste les favoris
roblox-launcher add <placeId> <nom> ajoute un favori
roblox-launcher rm <nom|placeId>    retire un favori
roblox-launcher <nom|placeId>       lance le jeu
```

Les données sont dans `%APPDATA%\roblox-launcher\` (`favorites.txt`, `accounts.txt`). Rien n'est stocké dans le dépôt.
