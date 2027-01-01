//! **First run: the game data.** Two ways in, both ending at the same folder:
//!
//! - **Copy it in** — the player's own 1.12.1 `Data` folder, copied into iNilla's Documents by
//!   Finder / the Apple Devices app (File Sharing), the Files app (iCloud Drive, a USB-C stick,
//!   a network share) or AirDrop. Checked and moved into place without a second copy.
//! - **Download it** — from the data host of an iNilla server, the player's own or their operator's:
//!   a manifest of the archives with their hashes, then each archive, resumable, verified.
//!
//! The app itself ships no Blizzard files; whichever way they arrive, they are the player's own.

use bevy_egui::egui;

use super::{hint, restart, row, Overlay, Panel};
use crate::inilla::data::DataState;
use crate::inilla::hud::GOLD;
use crate::inilla::Inilla;

pub(super) fn show(
    ui: &mut egui::Ui,
    overlay: &mut Overlay,
    inilla: &mut Inilla,
    data: &mut DataState,
) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        let st = &data.status;
        if st.complete() {
            ui.label(
                egui::RichText::new(format!(
                    "✔ Données prêtes. {} archives, {:.1} Go.",
                    st.present.len(),
                    st.total_bytes() as f64 / 1e9
                ))
                .color(egui::Color32::LIGHT_GREEN)
                .size(19.0),
            );
            if !st.missing_expected.is_empty() {
                hint(ui, &format!("Archives facultatives habituellement présentes : {}.", st.missing_expected.join(", ")));
            }
            if data.needs_restart() {
                ui.label("iNilla charge les archives au démarrage. Ferme et relance l’application pour jouer.");
                if ui.add(egui::Button::new(egui::RichText::new("Fermer iNilla maintenant").color(GOLD)).min_size(egui::vec2(200.0, 44.0))).clicked() {
                    inilla.settings.setup_done = true;
                    restart(inilla);
                }
                hint(ui, super::relaunch_hint());
            } else if ui.button("Continuer").clicked() {
                inilla.settings.setup_done = true;
                overlay.panel = Some(Panel::Launcher);
            }
            ui.separator();
        } else {
            ui.label(
                egui::RichText::new("Utilise les données de ton client World of Warcraft 1.12.1 (version 5875).")
                    .size(18.0),
            );
            hint(
                ui,
                "Prévois environ 5 Go pour les archives .MPQ du dossier Data de ton client. iNilla ne fournit aucun fichier Blizzard. Les données anglaises (enUS) et allemandes (deDE) sont prises en charge.",
            );
            if !st.present.is_empty() {
                ui.label(format!(
                    "{} archives trouvées. Archives manquantes : {}.",
                    st.present.len(),
                    st.missing_required.join(", ")
                ));
            }
        }

        if let Some((label, p)) = data.busy() {
            ui.separator();
            let frac = if p.bytes_total > 0 {
                p.bytes_done as f32 / p.bytes_total as f32
            } else if p.file_count > 0 {
                p.file_index as f32 / p.file_count as f32
            } else {
                0.0
            };
            ui.label(format!("{} : {} {}", super::fr(&label), p.state, p.file));
            ui.add(egui::ProgressBar::new(frac).show_percentage().desired_width(ui.available_width().min(560.0)));
            if p.bytes_total > 0 {
                ui.label(format!(
                    "{:.2} sur {:.2} Go",
                    p.bytes_done as f64 / 1e9,
                    p.bytes_total as f64 / 1e9
                ));
            }
            if label == "download" && ui.button("Pause").clicked() {
                data.pause();
            }
            hint(ui, "Garde iNilla ouvert et l’écran allumé. Le téléchargement reprendra au point d’arrêt si nécessaire.");
            return;
        }

        if let Some((ok, msg)) = &data.message {
            ui.colored_label(if *ok { egui::Color32::LIGHT_GREEN } else { egui::Color32::LIGHT_RED }, msg);
        }

        // ── 1 · copy it in ──
        ui.add_space(6.0);
        ui.label(egui::RichText::new("1 · Copier le dossier Data dans iNilla").strong().color(GOLD));
        ui.label(
            "• Depuis un Mac ou un PC, branche ton iPhone et ouvre le Finder (sous Windows, Appareils Apple ou iTunes) → iPhone → Fichiers → iNilla. Dans LiveContainer, choisis le dossier indiqué ci-dessous. Dépose le dossier Data ici.",
        );
        ui.label(format!(
            "• Sur iPhone, ouvre Fichiers → {} et colle le dossier Data depuis iCloud Drive, un disque USB-C ou un serveur.",
            inilla_platform::paths::files_location()
        ));
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new("Vérifier les données copiées").min_size(egui::vec2(220.0, 44.0))).clicked() {
                data.scan_import();
            }
            if ui.button("Revérifier après redémarrage").on_hover_text("Tout dossier copié avant le lancement est importé automatiquement.").clicked() {
                restart(inilla);
            }
        });

        // ── 2 · download it ──
        ui.add_space(10.0);
        ui.label(egui::RichText::new("2 · Télécharger les données du serveur").strong().color(GOLD));
        if overlay.data_url.is_empty() {
            // The server's own data URL, or where an iNilla server puts it: port 8099 beside the
            // realm the player already added.
            if let Some(url) = inilla.launcher.current_server().map(|s| match &s.data {
                Some(d) if !d.url.is_empty() => d.url.clone(),
                _ => format!("http://{}:8099/", s.host.trim()),
            }) {
                overlay.data_url = url;
            }
        }
        row(ui, "URL des données", |ui| {
            ui.add(egui::TextEdit::singleline(&mut overlay.data_url).hint_text("http://192.168.1.10:8099/").desired_width(360.0));
        });
        row(ui, "Jeton d’accès", |ui| {
            ui.add(egui::TextEdit::singleline(&mut overlay.data_token).password(true).hint_text("si le serveur le demande").desired_width(360.0));
        });
        hint(
            ui,
            "Un serveur iNilla utilise le port 8099 (github.com/Martze96/iNilla-server). Le jeton est nécessaire si le serveur le demande. Réserve cet accès aux personnes qui possèdent le jeu.",
        );
        let url = overlay.data_url.trim().to_string();
        let token = Some(overlay.data_token.clone());
        ui.horizontal(|ui| {
            if ui.add_enabled(!url.is_empty(), egui::Button::new("Vérifier le serveur").min_size(egui::vec2(160.0, 44.0))).clicked() {
                data.fetch_manifest(url.clone(), token.clone(), data.locale.clone());
            }
            if let Some(m) = &data.manifest {
                let free = data.free_bytes();
                let need = m.total_bytes().saturating_sub(data.status.total_bytes());
                let enough = free.is_none_or(|f| f > need + 200_000_000);
                let label = if data.status.present.is_empty() { "Télécharger" } else { "Télécharger ou reprendre" };
                if ui
                    .add_enabled(enough, egui::Button::new(egui::RichText::new(label).color(GOLD)).min_size(egui::vec2(180.0, 44.0)))
                    .clicked()
                {
                    data.download(token.clone());
                }
                if let Some(f) = free {
                    ui.label(format!("{:.1} Go libres", f as f64 / 1e9));
                    if !enough {
                        ui.colored_label(egui::Color32::LIGHT_RED, "espace insuffisant");
                    }
                }
            }
        });

        // ── the language, when the server has game data in more than one ──
        if let Some(locales) = data.locales.clone() {
            let current = data.locale.clone().unwrap_or_else(|| locales.default.clone());
            row(ui, "Langue", |ui| {
                for l in &locales.locales {
                    let name = inilla_core::addons::locale_name(&l.locale);
                    if ui.selectable_label(l.locale == current, name).clicked() && l.locale != current {
                        data.fetch_manifest(url.clone(), token.clone(), Some(l.locale.clone()));
                    }
                }
            });
            hint(
                ui,
                "Changer de langue ici remplace les archives actuelles par celles de la langue choisie (environ 5 Go). Certains textes dépendent aussi du serveur.",
            );
        }

        // ── addons ──
        if let Some(addons) = data.addons.clone().filter(|a| !a.addons.is_empty()) {
            ui.add_space(10.0);
            ui.label(egui::RichText::new("3 · Extensions du serveur").strong().color(GOLD));
            let installed = crate::inilla::data::addons_dir()
                .map(|d| inilla_core::addons::InstalledAddons::load(&d))
                .unwrap_or_default();
            for a in &addons.addons {
                let version = a.version.clone().unwrap_or_default();
                let state = match installed.addons.get(&a.name) {
                    Some(v) if *v == version => "installée",
                    Some(_) => "mise à jour disponible",
                    None => "non installée",
                };
                ui.label(format!(
                    "• {} {} — {:.1} Mo, {state}",
                    a.name,
                    version,
                    a.bytes() as f64 / 1e6
                ));
            }
            hint(
                ui,
                "Les extensions sont installées dans benilla-config/AddOns. Celles ajoutées manuellement sont conservées.",
            );
            if ui
                .add(egui::Button::new("Installer ou mettre à jour les extensions").min_size(egui::vec2(220.0, 44.0)))
                .clicked()
            {
                data.sync_addons(token.clone());
            }
        }
    });
}
