<div align="center">

<img src="assets/logo.svg" width="110" alt="Logo Roblox Launcher">

# Roblox Launcher

**Lance tes jeux Roblox en un clic, sur plusieurs comptes en même temps.**

![Rust](https://img.shields.io/badge/Rust-1.100-CE422B?logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&logoColor=white)
![egui](https://img.shields.io/badge/UI-egui-4B7BEC)
![Installation](https://img.shields.io/badge/installateur-Windows-2EA44F)

[📥 Télécharger](../../releases/latest) · [✨ Fonctions](#-fonctions) · [🚀 Utilisation](#-utilisation) · [🔐 Sécurité](#-sécurité)

<img src="assets/screenshot.png" width="720" alt="Fenêtre du launcher : tableau de bord sombre avec statistiques, favoris en pilules colorées et boutons Jouer">

</div>

---

## ✨ Fonctions

| | Fonction | Détail |
|---|---|---|
| ⭐ | **Favoris** | Ajoute un jeu par son ID ou en collant le lien `roblox.com/games/...` |
| ▶️ | **Jouer en un clic** | Ouvre Roblox directement dans le jeu choisi |
| 🪟 | **Multi-instance** | Plusieurs fenêtres Roblox ouvertes en même temps |
| 👥 | **Choix du compte** | Lance chaque jeu avec le compte de ton choix |
| 🔒 | **Comptes chiffrés** | Cookies protégés par ta session Windows (DPAPI) |
| 🔄 | **Mises à jour** | Bouton dans les Paramètres, installateur Windows |
| ⌨️ | **Ligne de commande** | Toutes les actions marchent aussi sans la fenêtre |

## 📥 Installation

1. Va dans [**Releases**](../../releases/latest).
2. Télécharge **`roblox-launcher-setup.exe`** et lance-le (pas besoin d'être administrateur).
3. Le launcher s'ouvre ; il est aussi dans le menu Démarrer.

Version portable : `roblox-launcher-vX.Y.Z.exe`, un seul fichier à double-cliquer.

### 🔄 Mises à jour
**Paramètres** → **Rechercher une mise à jour** → **Installer**. L'app télécharge le nouvel installateur, se ferme et se relance à jour. Un point rouge sur ⚙ signale une nouvelle version.

> [!NOTE]
> Il faut que **Roblox** soit déjà installé (version du site roblox.com).

## 🚀 Utilisation

### ⭐ Ajouter un jeu
Dans **Ajouter un jeu**, colle l'ID ou le lien de la page du jeu, donne-lui un nom, puis clique sur **Ajouter le jeu**.

### 🪟 Plusieurs Roblox en même temps
1. Ferme tous les Roblox ouverts.
2. Clique sur **Multi-instance : OFF** en haut (il passe à ON).
3. Clique sur **Jouer** autant de fois que tu veux.

> [!IMPORTANT]
> Garde le launcher ouvert : le fermer ferme les Roblox en trop.

### 👥 Jouer avec un autre compte
1. Connecte-toi au compte sur roblox.com dans ton navigateur.
2. `F12` → **Application** → **Cookies** → `roblox.com` → copie la valeur de `.ROBLOSECURITY`.
3. Onglet ☻ **Comptes** → **Ajouter un compte** → un nom + le cookie → **Ajouter le compte**.
4. Clique **Utiliser** sur ce compte (ou choisis-le dans le menu **Compte** en haut), puis **Jouer**.

> [!TIP]
> Ne clique pas sur « Se déconnecter » sur le site après avoir copié le cookie : ça l'invalide. Efface plutôt les cookies du navigateur.

## 🔐 Sécurité

> [!CAUTION]
> Le cookie `.ROBLOSECURITY` donne un **accès complet** au compte. Ne le donne à personne, et méfie-toi de tout outil qui te le demande sans montrer son code.

- 🔒 Les cookies sont chiffrés avec **DPAPI** : seul ton compte Windows, sur ton PC, peut les relire.
- 🌐 Ils ne sont envoyés qu'à `auth.roblox.com`, pour obtenir un ticket de connexion.
- 📁 Tes données restent dans `%APPDATA%\roblox-launcher\` (`favorites.txt`, `accounts.txt`), jamais dans ce dépôt.
- 🧾 Le code est court et lisible : [`src/roblox.rs`](src/roblox.rs) contient tout ce qui touche à Windows et à Roblox.

## ⌨️ Ligne de commande

```text
roblox-launcher                     ouvre la fenêtre
roblox-launcher list                liste les favoris
roblox-launcher add <placeId> <nom> ajoute un favori (ID ou lien)
roblox-launcher rm <nom|placeId>    retire un favori
roblox-launcher <nom|placeId>       lance le jeu
```

## 🛠️ Compiler

Prérequis : [Rust](https://rustup.rs) (toolchain `msvc`) et les **Visual Studio Build Tools** (charge de travail C++).

```powershell
cargo test
cargo build --release
.\target\release\roblox-launcher.exe
```

## 🏷️ Publier une version

Les releases sont **automatiques** : change `version` dans [`Cargo.toml`](Cargo.toml), commit et pousse sur `main`.
GitHub Actions teste, compile et publie l'exe dans une nouvelle release `vX.Y.Z`.

```toml
[package]
version = "0.4.0"   # ← nouvelle version = nouvelle release
```

## 📂 Structure

```text
src/
├── main.rs    favoris + ligne de commande
├── gui.rs     fenêtre (egui)
└── roblox.rs  lancement, multi-instance, comptes chiffrés
```

---

<div align="center">
<sub>Projet perso non officiel, sans lien avec Roblox Corporation.</sub>
</div>
