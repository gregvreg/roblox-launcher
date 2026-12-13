use crate::{
    add, launch, parse_place_id,
    roblox::{self, Accounts, MultiInstance},
    save, update, Favs,
};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2,
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

// Palette de la maquette : fond noir, cartes gris très foncé, accents citron vert / orange / blanc.
const BG: Color32 = Color32::from_rgb(10, 10, 10);
const CARD: Color32 = Color32::from_rgb(28, 28, 30);
const FIELD: Color32 = Color32::from_rgb(44, 44, 47);
const LIME: Color32 = Color32::from_rgb(197, 242, 58);
const ORANGE: Color32 = Color32::from_rgb(247, 147, 26);
const WHITE: Color32 = Color32::from_rgb(242, 242, 242);
const MUTED: Color32 = Color32::from_rgb(140, 140, 145);
const RED: Color32 = Color32::from_rgb(229, 72, 77);
const ACCENTS: [Color32; 3] = [LIME, ORANGE, WHITE];
const PILL: CornerRadius = CornerRadius::same(255);
const REPO_URL: &str = "https://github.com/gregvreg/roblox-launcher";

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Games,
    Accounts,
    Settings,
}

#[derive(Clone)]
enum Upd {
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Installing,
    Error(String),
}

struct App {
    path: PathBuf,
    favs: Favs,
    accounts_path: PathBuf,
    accounts: Accounts,
    selected: Option<usize>,
    multi: Option<MultiInstance>,
    page: Page,
    search: String,
    new_id: String,
    new_name: String,
    focus_add: bool,
    acc_name: String,
    acc_cookie: String,
    status: String,
    upd: Arc<Mutex<Upd>>,
}

pub fn run(path: PathBuf, favs: Favs) -> Result<(), String> {
    let accounts_path = path.with_file_name("accounts.txt");
    let app = App {
        accounts: roblox::load_accounts(&accounts_path),
        accounts_path,
        path,
        favs,
        selected: None,
        multi: None,
        page: Page::Games,
        search: String::new(),
        new_id: String::new(),
        new_name: String::new(),
        focus_add: false,
        acc_name: String::new(),
        acc_cookie: String::new(),
        status: String::new(),
        upd: Arc::new(Mutex::new(Upd::Idle)),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1040.0, 700.0])
            .with_min_inner_size([860.0, 580.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Roblox Launcher",
        options,
        Box::new(|cc| {
            setup_style(&cc.egui_ctx);
            spawn_check(cc.egui_ctx.clone(), app.upd.clone());
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())
}

// ---------- Style ----------

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

fn setup_style(ctx: &egui::Context) {
    // Segoe UI est sur tous les Windows ; s'il manque, on garde les polices d'egui (emoji compris en secours).
    let mut fonts = egui::FontDefinitions::default();
    let base = fonts.families[&FontFamily::Proportional].clone();
    let dir = PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
    for (file, family) in [("segoeui.ttf", FontFamily::Proportional), ("segoeuib.ttf", FontFamily::Name("bold".into()))] {
        let mut list = base.clone();
        if let Ok(data) = std::fs::read(dir.join(file)) {
            fonts.font_data.insert(file.into(), Arc::new(egui::FontData::from_owned(data)));
            list.insert(0, file.into());
        }
        fonts.families.insert(family, list);
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(10.0, 10.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
        for (style, size) in [(egui::TextStyle::Body, 15.0), (egui::TextStyle::Button, 15.0), (egui::TextStyle::Small, 12.0)] {
            s.text_styles.insert(style, FontId::proportional(size));
        }
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.extreme_bg_color = FIELD;
        v.hyperlink_color = LIME;
        v.selection.bg_fill = Color32::from_rgb(90, 110, 30);
        v.selection.stroke = Stroke::new(1.0, LIME);
        v.widgets.noninteractive.bg_stroke = Stroke::NONE;
        for (w, fill) in [
            (&mut v.widgets.inactive, FIELD),
            (&mut v.widgets.hovered, Color32::from_rgb(60, 60, 64)),
            (&mut v.widgets.active, Color32::from_rgb(72, 72, 76)),
            (&mut v.widgets.open, FIELD),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::NONE;
            w.corner_radius = CornerRadius::same(14);
        }
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(80, 80, 85));
    });
}

// ---------- Petits composants ----------

fn card<R>(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(24))
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).font(bold(15.0)).color(WHITE));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new("•••").color(MUTED)));
            });
            ui.add_space(6.0);
            add_contents(ui)
        })
        .inner
}

fn pill(ui: &mut egui::Ui, text: &str, fill: Color32) -> egui::Response {
    let fg = if fill == FIELD || fill == CARD { WHITE } else { Color32::BLACK };
    ui.add(
        egui::Button::new(RichText::new(text).font(bold(14.0)).color(fg))
            .fill(fill)
            .corner_radius(PILL)
            .min_size(Vec2::new(0.0, 36.0)),
    )
}

fn round_icon(ui: &mut egui::Ui, icon: &str, active: bool, tip: &str) -> egui::Response {
    let (fill, fg) = if active { (LIME, Color32::BLACK) } else { (CARD, WHITE) };
    ui.add(
        egui::Button::new(RichText::new(icon).size(20.0).color(fg))
            .fill(fill)
            .corner_radius(PILL)
            .min_size(Vec2::splat(50.0)),
    )
    .on_hover_text(tip)
}

fn avatar(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32, size: f32) -> egui::Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().circle_filled(rect.center(), size / 2.0, bg);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, bold(size * 0.42), fg);
    rect
}

fn badge(ui: &egui::Ui, rect: egui::Rect) {
    let c = rect.right_top() + Vec2::new(-6.0, 6.0);
    ui.painter().circle(c, 7.0, RED, Stroke::new(2.0, BG));
}

fn initial(name: &str) -> String {
    name.chars().next().map_or("?".into(), |c| c.to_uppercase().to_string())
}

fn field(ui: &mut egui::Ui, text: &mut String, hint: &str, password: bool) -> egui::Response {
    ui.add(
        egui::TextEdit::singleline(text)
            .hint_text(hint)
            .password(password)
            .margin(Margin::symmetric(12, 9))
            .desired_width(f32::INFINITY),
    )
}

/// Ligne de liste façon « barre de timeline » de la maquette : pastille colorée, avatar, texte, boutons à droite.
fn row(ui: &mut egui::Ui, color: Color32, title: &str, sub: &str, buttons: impl FnOnce(&mut egui::Ui)) {
    Frame::new().fill(color).corner_radius(PILL).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            avatar(ui, &initial(title), Color32::BLACK, color, 38.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new(title).font(bold(15.0)).color(Color32::BLACK));
                ui.label(RichText::new(sub).size(12.0).color(Color32::from_rgb(60, 60, 60)));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), buttons);
        });
    });
}

fn row_button(ui: &mut egui::Ui, text: &str, accent: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).font(bold(13.0)).color(accent))
            .fill(Color32::BLACK)
            .corner_radius(PILL)
            .min_size(Vec2::new(0.0, 32.0)),
    )
}

fn stat(ui: &mut egui::Ui, title: &str, value: &str, sub: &str, color: Color32, dots: usize) {
    card(ui, title, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("▲").size(12.0).color(color));
            ui.label(RichText::new(value).font(bold(34.0)).color(WHITE));
        });
        ui.label(RichText::new(sub).size(13.0).color(MUTED));
        // Un point par élément, comme la grille de points de la maquette.
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
        let max = ((rect.width() / 16.0) as usize).max(1);
        for i in 0..max {
            let c = if i < dots { color } else { FIELD };
            ui.painter().circle_filled(rect.left_center() + Vec2::new(6.0 + i as f32 * 16.0, 0.0), 5.0, c);
        }
    });
}

fn spawn_check(ctx: egui::Context, upd: Arc<Mutex<Upd>>) {
    *upd.lock().unwrap() = Upd::Checking;
    std::thread::spawn(move || {
        let r = match update::check() {
            Ok(Some(tag)) => Upd::Available(tag),
            Ok(None) => Upd::UpToDate,
            Err(e) => Upd::Error(e),
        };
        *upd.lock().unwrap() = r;
        ctx.request_repaint();
    });
}

fn spawn_install(ctx: egui::Context, upd: Arc<Mutex<Upd>>, tag: String) {
    *upd.lock().unwrap() = Upd::Installing;
    std::thread::spawn(move || match update::install(&tag) {
        // L'installateur remplace l'exe : il faut que l'app soit fermée.
        Ok(()) => std::process::exit(0),
        Err(e) => {
            *upd.lock().unwrap() = Upd::Error(e);
            ctx.request_repaint();
        }
    });
}

// ---------- Fenêtre ----------

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let upd = self.upd.lock().unwrap().clone();

        egui::Panel::left("nav")
            .exact_size(90.0)
            .resizable(false)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(20, 24)))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    avatar(ui, "R", WHITE, Color32::BLACK, 50.0);
                    ui.add_space(30.0);
                    for (page, icon, tip) in [
                        (Page::Games, "★", "Mes jeux"),
                        (Page::Accounts, "☻", "Comptes"),
                        (Page::Settings, "⚙", "Paramètres"),
                    ] {
                        let r = round_icon(ui, icon, self.page == page, tip);
                        if page == Page::Settings && matches!(upd, Upd::Available(_)) {
                            badge(ui, r.rect);
                        }
                        if r.clicked() {
                            self.page = page;
                        }
                        ui.add_space(4.0);
                    }
                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        if round_icon(ui, "＋", false, "Ajouter un jeu").clicked() {
                            self.page = Page::Games;
                            self.focus_add = true;
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin { left: 8, right: 28, top: 24, bottom: 20 }))
            .show(ui, |ui| {
                self.top_bar(ui, &upd);
                ui.add_space(14.0);
                let title = match self.page {
                    Page::Games => "MES JEUX",
                    Page::Accounts => "COMPTES",
                    Page::Settings => "PARAMÈTRES",
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).font(bold(36.0)).color(WHITE));
                    if !self.status.is_empty() {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(&self.status).color(MUTED));
                        });
                    }
                });
                ui.add_space(10.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.page {
                    Page::Games => self.games_page(ui),
                    Page::Accounts => self.accounts_page(ui),
                    Page::Settings => self.settings_page(ui, &upd),
                });
            });
    }
}

impl App {
    fn account_name(&self) -> &str {
        self.selected.map_or("Compte Roblox", |i| self.accounts[i].0.as_str())
    }

    fn top_bar(&mut self, ui: &mut egui::Ui, upd: &Upd) {
        ui.horizontal(|ui| {
            ui.add_sized(
                [240.0, 36.0],
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("🔍  Rechercher un jeu")
                    .margin(Margin::symmetric(14, 9)),
            );
            if !self.search.is_empty() {
                self.page = Page::Games;
            }

            let current = self.account_name().to_string();
            egui::ComboBox::from_id_salt("account")
                .selected_text(RichText::new(format!("Compte : {current}")).font(bold(14.0)))
                .height(300.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.selected, None, "Compte Roblox (app)");
                    for (i, (name, _)) in self.accounts.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, Some(i), name);
                    }
                });

            let on = self.multi.is_some();
            let label = if on { "Multi-instance : ON" } else { "Multi-instance : OFF" };
            if pill(ui, label, if on { LIME } else { FIELD })
                .on_hover_text("Active-le AVANT d'ouvrir Roblox, et garde le launcher ouvert : le fermer ferme les Roblox en trop.")
                .clicked()
            {
                if on {
                    self.multi = None;
                    self.status = "Multi-instance désactivé.".into();
                } else {
                    match MultiInstance::enable() {
                        Ok(m) => {
                            self.multi = Some(m);
                            self.status = "Multi-instance activé.".into();
                        }
                        Err(e) => self.status = e,
                    }
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = avatar(ui, &initial(&current), WHITE, Color32::BLACK, 46.0);
                if matches!(upd, Upd::Available(_)) {
                    badge(ui, r);
                }
                ui.with_layout(Layout::top_down(Align::Max), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new(&current).font(bold(14.0)).color(WHITE));
                    ui.label(RichText::new(format!("v{}", update::CURRENT)).size(12.0).color(MUTED));
                });
            });
        });
    }

    fn games_page(&mut self, ui: &mut egui::Ui) {
        ui.columns(3, |c| {
            stat(&mut c[0], "JEUX", &self.favs.len().to_string(), "favoris enregistrés", LIME, self.favs.len());
            stat(&mut c[1], "COMPTES", &(self.accounts.len() + 1).to_string(), "dont le compte de l'app", ORANGE, self.accounts.len() + 1);
            let on = self.multi.is_some();
            stat(&mut c[2], "MULTI-INSTANCE", if on { "ON" } else { "OFF" }, "plusieurs Roblox à la fois", if on { LIME } else { MUTED }, on as usize * 99);
        });
        ui.add_space(4.0);

        let left = (ui.available_width() - 10.0) * 0.62;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left);
                self.games_card(ui);
            });
            ui.vertical(|ui| self.add_game_card(ui));
        });
    }

    fn games_card(&mut self, ui: &mut egui::Ui) {
        card(ui, "MES FAVORIS", |ui| {
            let q = self.search.trim().to_lowercase();
            let shown: Vec<usize> = (0..self.favs.len())
                .filter(|&i| q.is_empty() || self.favs[i].1.to_lowercase().contains(&q) || self.favs[i].0.to_string().contains(&q))
                .collect();
            if shown.is_empty() {
                ui.label(RichText::new(if q.is_empty() { "Aucun favori : ajoute un jeu à droite." } else { "Aucun jeu ne correspond." }).color(MUTED));
            }
            let (mut play, mut remove) = (None, None);
            for i in shown {
                let (id, name) = &self.favs[i];
                row(ui, ACCENTS[i % 3], name, &format!("placeId {id}"), |ui| {
                    if ui.add(egui::Button::new(RichText::new("✕").color(Color32::BLACK)).frame(false)).on_hover_text("Retirer").clicked() {
                        remove = Some(i);
                    }
                    if row_button(ui, "►  Jouer", ACCENTS[i % 3]).clicked() {
                        play = Some(i);
                    }
                });
            }
            if let Some(i) = play {
                let (id, name) = self.favs[i].clone();
                let result = match self.selected {
                    None => launch(id),
                    Some(a) => roblox::launch_as(&self.accounts[a].1, id),
                };
                self.status = match result {
                    Ok(()) => format!("Lancement de {name}…"),
                    Err(e) => e,
                };
            }
            if let Some(i) = remove {
                let (_, name) = self.favs.remove(i);
                self.status = match save(&self.path, &self.favs) {
                    Ok(()) => format!("{name} retiré."),
                    Err(e) => e,
                };
            }
        });
    }

    fn add_game_card(&mut self, ui: &mut egui::Ui) {
        card(ui, "AJOUTER UN JEU", |ui| {
            ui.label(RichText::new("ID ou lien roblox.com/games/…").color(MUTED));
            let r = field(ui, &mut self.new_id, "2753915549", false);
            if std::mem::take(&mut self.focus_add) {
                r.request_focus();
            }
            ui.label(RichText::new("Nom").color(MUTED));
            let enter = field(ui, &mut self.new_name, "Blox Fruits", false).lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.add_space(4.0);
            if pill(ui, "＋  Ajouter le jeu", LIME).clicked() || enter {
                match parse_place_id(&self.new_id) {
                    Some(id) if !self.new_name.trim().is_empty() => {
                        add(&mut self.favs, id, &self.new_name);
                        self.status = match save(&self.path, &self.favs) {
                            Ok(()) => format!("{} ajouté.", self.new_name.trim()),
                            Err(e) => e,
                        };
                        self.new_id.clear();
                        self.new_name.clear();
                    }
                    _ => self.status = "Il faut un ID (ou lien roblox.com/games/...) et un nom.".into(),
                }
            }
        });
    }

    fn accounts_page(&mut self, ui: &mut egui::Ui) {
        let left = (ui.available_width() - 10.0) * 0.55;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left);
                card(ui, "MES COMPTES", |ui| {
                    let mut remove = None;
                    let active = self.selected.is_none();
                    row(ui, LIME, "Compte Roblox (app)", "le compte connecté dans l'app Roblox", |ui| {
                        if row_button(ui, if active { "✓  Actif" } else { "Utiliser" }, LIME).clicked() {
                            self.selected = None;
                        }
                    });
                    for (i, (name, _)) in self.accounts.iter().enumerate() {
                        let color = ACCENTS[(i + 1) % 3];
                        let active = self.selected == Some(i);
                        row(ui, color, name, "cookie chiffré (DPAPI)", |ui| {
                            if ui.add(egui::Button::new(RichText::new("✕").color(Color32::BLACK)).frame(false)).on_hover_text("Retirer le compte").clicked() {
                                remove = Some(i);
                            }
                            if row_button(ui, if active { "✓  Actif" } else { "Utiliser" }, color).clicked() {
                                self.selected = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove {
                        let (name, _) = self.accounts.remove(i);
                        self.selected = None;
                        self.status = match roblox::save_accounts(&self.accounts_path, &self.accounts) {
                            Ok(()) => format!("Compte {name} retiré."),
                            Err(e) => e,
                        };
                    }
                });
            });
            ui.vertical(|ui| {
                card(ui, "AJOUTER UN COMPTE", |ui| {
                    ui.label(
                        RichText::new(
                            "Le cookie .ROBLOSECURITY donne un accès complet au compte : ne le donne à personne. \
                             Il est chiffré avec ta session Windows et ne quitte ton PC que vers roblox.com.",
                        )
                        .size(13.0)
                        .color(ORANGE),
                    );
                    ui.label(RichText::new("Nom").color(MUTED));
                    field(ui, &mut self.acc_name, "Mon alt", false);
                    ui.label(RichText::new("Cookie .ROBLOSECURITY").color(MUTED));
                    field(ui, &mut self.acc_cookie, "_|WARNING:-DO-NOT-SHARE-THIS…", true);
                    ui.add_space(4.0);
                    if pill(ui, "＋  Ajouter le compte", ORANGE).clicked() {
                        let name = self.acc_name.trim().replace(['\t', '\n', '\r'], " ");
                        self.status = match roblox::encrypt_cookie(&self.acc_cookie) {
                            _ if name.is_empty() => "Donne un nom au compte.".into(),
                            Ok(blob) => {
                                self.accounts.retain(|(n, _)| !n.eq_ignore_ascii_case(&name));
                                self.accounts.push((name.clone(), blob));
                                self.acc_name.clear();
                                self.acc_cookie.clear();
                                self.selected = None;
                                match roblox::save_accounts(&self.accounts_path, &self.accounts) {
                                    Ok(()) => format!("Compte {name} ajouté."),
                                    Err(e) => e,
                                }
                            }
                            Err(e) => e,
                        };
                    }
                });
            });
        });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui, upd: &Upd) {
        card(ui, "MISE À JOUR", |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("v{}", update::CURRENT)).font(bold(34.0)).color(WHITE));
                ui.label(RichText::new("version installée").color(MUTED));
            });
            let (text, color) = match upd {
                Upd::Idle => (String::new(), MUTED),
                Upd::Checking => ("Recherche d'une mise à jour…".into(), MUTED),
                Upd::UpToDate => ("✓  Tu as la dernière version.".into(), LIME),
                Upd::Available(tag) => (format!("Nouvelle version disponible : {tag}"), ORANGE),
                Upd::Installing => ("Téléchargement de l'installateur… l'app va se relancer.".into(), LIME),
                Upd::Error(e) => (e.clone(), RED),
            };
            if !text.is_empty() {
                ui.horizontal(|ui| {
                    if matches!(upd, Upd::Checking | Upd::Installing) {
                        ui.spinner();
                    }
                    ui.label(RichText::new(text).color(color));
                });
            }
            ui.horizontal(|ui| {
                let busy = matches!(upd, Upd::Checking | Upd::Installing);
                if ui.add_enabled_ui(!busy, |ui| pill(ui, "⟳  Rechercher une mise à jour", FIELD)).inner.clicked() {
                    spawn_check(ui.ctx().clone(), self.upd.clone());
                }
                if let Upd::Available(tag) = upd {
                    if pill(ui, &format!("↓  Installer {tag}"), LIME).clicked() {
                        spawn_install(ui.ctx().clone(), self.upd.clone(), tag.clone());
                    }
                }
            });
        });
        ui.add_space(4.0);
        ui.columns(2, |c| {
            card(&mut c[0], "DONNÉES", |ui| {
                let dir = self.path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                ui.label(RichText::new("Favoris et comptes chiffrés :").color(MUTED));
                ui.label(RichText::new(&dir).monospace().size(12.0));
                if pill(ui, "📂  Ouvrir le dossier", FIELD).clicked() {
                    let _ = std::fs::create_dir_all(&dir);
                    self.status = roblox::shell_open(&dir).err().unwrap_or_default();
                }
            });
            card(&mut c[1], "À PROPOS", |ui| {
                ui.label(RichText::new("Roblox Launcher : favoris, multi-instance et multi-compte.").color(MUTED));
                ui.hyperlink_to("Code source sur GitHub", REPO_URL);
            });
        });
    }
}
