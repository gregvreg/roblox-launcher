use crate::{
    add, launch, parse_place_id,
    roblox::{self, Accounts, MultiInstance},
    save, Favs,
};
use eframe::egui;
use std::path::PathBuf;

const APP_ACCOUNT: &str = "App Roblox (compte connecté)";

struct App {
    path: PathBuf,
    favs: Favs,
    accounts_path: PathBuf,
    accounts: Accounts,
    selected: Option<usize>,
    multi: Option<MultiInstance>,
    new_id: String,
    new_name: String,
    acc_name: String,
    acc_cookie: String,
    status: String,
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
        new_id: String::new(),
        new_name: String::new(),
        acc_name: String::new(),
        acc_cookie: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native("Roblox Launcher", options, Box::new(|_cc| Ok(Box::new(app))))
        .map_err(|e| e.to_string())
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            // ---- Multi-instance + compte ----
            let mut multi = self.multi.is_some();
            if ui
                .checkbox(&mut multi, "Multi-instance (plusieurs Roblox en même temps)")
                .on_hover_text("Active-le AVANT d'ouvrir Roblox, et garde le launcher ouvert : le fermer ferme les Roblox en trop.")
                .changed()
            {
                if multi {
                    match MultiInstance::enable() {
                        Ok(m) => {
                            self.multi = Some(m);
                            self.status = "Multi-instance activé.".into();
                        }
                        Err(e) => self.status = e,
                    }
                } else {
                    self.multi = None;
                    self.status = "Multi-instance désactivé.".into();
                }
            }

            ui.horizontal(|ui| {
                ui.label("Compte");
                let current = self.selected.map_or(APP_ACCOUNT, |i| self.accounts[i].0.as_str()).to_string();
                egui::ComboBox::from_id_salt("account").selected_text(current).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.selected, None, APP_ACCOUNT);
                    for (i, (name, _)) in self.accounts.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, Some(i), name);
                    }
                });
                if let Some(i) = self.selected {
                    if ui.small_button("Retirer le compte").clicked() {
                        self.accounts.remove(i);
                        self.selected = None;
                        self.status = roblox::save_accounts(&self.accounts_path, &self.accounts).err().unwrap_or_default();
                    }
                }
            });

            ui.separator();
            ui.heading("Mes jeux");
            if self.favs.is_empty() {
                ui.weak("Aucun favori : ajoute un jeu ci-dessous.");
            }
            let mut remove = None;
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                for (i, (id, name)) in self.favs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.button("Jouer").clicked() {
                            let result = match self.selected {
                                None => launch(*id),
                                Some(a) => roblox::launch_as(&self.accounts[a].1, *id),
                            };
                            self.status = match result {
                                Ok(()) => format!("Lancement de {name}…"),
                                Err(e) => e,
                            };
                        }
                        ui.label(name);
                        ui.weak(id.to_string());
                        if ui.small_button("Retirer").clicked() {
                            remove = Some(i);
                        }
                    });
                }
            });
            if let Some(i) = remove {
                self.favs.remove(i);
                self.status = save(&self.path, &self.favs).err().unwrap_or_default();
            }

            ui.separator();
            ui.heading("Ajouter un jeu");
            egui::Grid::new("add_game").num_columns(2).show(ui, |ui| {
                ui.label("ID ou lien");
                ui.text_edit_singleline(&mut self.new_id);
                ui.end_row();
                ui.label("Nom");
                ui.text_edit_singleline(&mut self.new_name);
                ui.end_row();
            });
            if ui.button("Ajouter le jeu").clicked() {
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

            ui.separator();
            egui::CollapsingHeader::new("Ajouter un compte").show(ui, |ui| {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    "Le cookie .ROBLOSECURITY donne un accès complet au compte : ne le donne à personne. \
                     Il est chiffré avec ta session Windows et ne quitte ton PC que vers roblox.com.",
                );
                egui::Grid::new("add_account").num_columns(2).show(ui, |ui| {
                    ui.label("Nom");
                    ui.text_edit_singleline(&mut self.acc_name);
                    ui.end_row();
                    ui.label("Cookie");
                    ui.add(egui::TextEdit::singleline(&mut self.acc_cookie).password(true));
                    ui.end_row();
                });
                if ui.button("Ajouter le compte").clicked() {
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

            ui.separator();
            ui.label(&self.status);
        });
    }
}
