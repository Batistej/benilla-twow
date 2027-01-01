//! **Settings**: iNilla's own switches, grouped for a thumb. Game settings (graphics details,
//! sound volumes, key bindings, the interface options) stay in the stock options windows — the
//! Game menu is one tap away on the radial.

use bevy_egui::egui;

use benilla_world::build_id::BuildId;
use inilla_core::pad::{Layer, PadBinding, PadButton, PadProfile, Special};
use inilla_core::settings::Quality;
use inilla_core::touch::default_layout;

use super::{hint, row, Overlay, Panel, SettingsTab};
use crate::inilla::data::DataState;
use crate::inilla::hud::GOLD;
use crate::inilla::pad::PadHud;
use crate::inilla::Inilla;

pub(super) fn show(
    ui: &mut egui::Ui,
    overlay: &mut Overlay,
    inilla: &mut Inilla,
    data: &DataState,
    pad: &PadHud,
    build: &BuildId,
) {
    ui.horizontal_wrapped(|ui| {
        for (tab, label) in [
            (SettingsTab::General, "Général"),
            (SettingsTab::Touch, "Tactile"),
            (SettingsTab::Controller, "Manette"),
            (SettingsTab::Audio, "Audio"),
            (SettingsTab::Debug, "Diagnostic"),
            (SettingsTab::About, "À propos"),
        ] {
            if ui
                .add(egui::Button::selectable(
                    overlay.tab == tab,
                    egui::RichText::new(label).size(18.0),
                ))
                .clicked()
            {
                overlay.tab = tab;
            }
        }
    });
    ui.separator();
    egui::ScrollArea::vertical().show(ui, |ui| match overlay.tab {
        SettingsTab::General => general(ui, inilla),
        SettingsTab::Touch => touch(ui, overlay, inilla),
        SettingsTab::Controller => controller(ui, inilla, pad),
        SettingsTab::Audio => audio(ui, inilla),
        SettingsTab::Debug => debug(ui, overlay, inilla),
        SettingsTab::About => about(ui, inilla, data, build),
    });
}

fn general(ui: &mut egui::Ui, k: &mut Inilla) {
    let s = &mut k.settings;
    row(ui, "Graphismes", |ui| {
        for q in Quality::ALL {
            ui.radio_value(&mut s.quality, q, super::fr(q.label()));
        }
    });
    hint(ui, "Le mode Économie limite le jeu à 30 images/s et réduit la distance de vue. Élevé utilise la fréquence de l’écran. Personnalisé conserve les réglages vidéo du jeu.");
    row(ui, "Résolution 3D", |ui| {
        ui.add(
            egui::Slider::new(&mut s.render_scale, 0.5..=1.0)
                .step_by(0.05)
                .custom_formatter(|v, _| format!("{:.0} %", v * 100.0)),
        );
    });
    hint(ui, "La résolution du monde en 3D change sans réduire la netteté de l’interface. Essaie 80 % sur iPhone.");
    let mut auto = s.ui_scale == 0.0;
    row(ui, "Taille de l’interface", |ui| {
        if ui.checkbox(&mut auto, "Automatique").changed() {
            s.ui_scale = if auto { 0.0 } else { 1.25 };
        }
        if !auto {
            ui.add(egui::Slider::new(&mut s.ui_scale, 0.64..=1.5).step_by(0.01));
        }
    });
    hint(
        ui,
        "Sur téléphone, le réglage automatique utilise une échelle de 1,25 pour garder les boutons accessibles sans masquer les fenêtres.",
    );
    #[cfg(target_os = "ios")]
    if let Some(home) = std::env::var_os("BENILLA_HOME") {
        let path = std::path::PathBuf::from(home).join("inilla-locale.txt");
        let id = egui::Id::new("inilla-locale-v4");
        let mut current = ui.data_mut(|d| d.get_temp::<String>(id))
            .unwrap_or_else(|| std::fs::read_to_string(&path).unwrap_or_default());
        ui.horizontal(|ui| {
            ui.label("Langue");
            for (tag, label) in [("", "Auto"), ("frFR", "Français"), ("enUS", "Anglais")] {
                if ui.selectable_label(current == tag, label).clicked() {
                    current = match std::fs::write(&path, tag) {
                        Ok(()) => tag.to_owned(),
                        Err(_) => "error".to_owned(),
                    };
                }
            }
        });
        if current == "error" {
            ui.label("Enregistrement impossible");
        }
        ui.data_mut(|d| d.insert_temp(id, current));
        hint(ui, "Relance iNilla. Les textes en français nécessitent les données frFR.");
    }
    ui.checkbox(&mut s.keep_screen_on, "Garder l’écran allumé en jeu");
    ui.checkbox(
        &mut s.auto_keyboard,
        "Clavier automatique en jeu",
    );
    ui.checkbox(&mut s.haptics, "Retour haptique");
    ui.checkbox(
        &mut s.compact_stock_ui,
        "Interface compacte (masquer les griffons)",
    );
    ui.checkbox(
        &mut s.island_margin,
        "Éviter la Dynamic Island",
    );
    hint(ui, "Les fenêtres et les boutons restent à l’écart de l’encoche. Le monde continue de remplir l’écran.");
}

fn touch(ui: &mut egui::Ui, overlay: &mut Overlay, k: &mut Inilla) {
    let l = &mut k.layout;
    ui.checkbox(&mut l.enabled, "Afficher les commandes tactiles");
    ui.checkbox(
        &mut k.settings.hide_touch_with_controller,
        "Masquer les commandes quand la manette est utilisée",
    );
    row(ui, "Taille", |ui| {
        ui.add(egui::Slider::new(&mut l.hud_scale, 0.6..=1.6).step_by(0.05));
    });
    row(ui, "Opacité", |ui| {
        ui.add(egui::Slider::new(&mut l.opacity, 0.15..=1.0).step_by(0.05));
    });
    row(ui, "Vue", |ui| {
        let views = l.views.clone();
        for v in views {
            ui.radio_value(&mut l.active_view, v.clone(), super::fr(&v));
        }
    });
    hint(ui, "Combat affiche les actions, Exploration les déplacements, Social les interactions et Minimal les commandes essentielles. Le bouton de vue permet de changer de mode en jeu.");
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(egui::RichText::new("Modifier la disposition…").color(GOLD))
                    .min_size(egui::vec2(160.0, 44.0)),
            )
            .clicked()
        {
            overlay.panel = Some(Panel::Editor);
        }
        if ui.button("Réinitialiser la disposition").clicked() {
            let enabled = l.enabled;
            *l = default_layout();
            l.enabled = enabled;
        }
    });
    ui.separator();
    ui.label(egui::RichText::new("Gestes").strong());
    let f = &mut l.feel;
    row(ui, "Sensibilité de la caméra", |ui| {
        ui.add(egui::Slider::new(&mut f.look_sensitivity, 0.3..=4.0).step_by(0.1));
    });
    ui.checkbox(&mut f.invert_y, "Inverser l’axe vertical");
    ui.checkbox(
        &mut f.drag_turns_character,
        "Faire pivoter le personnage avec la caméra",
    );
    row(ui, "Appui long (clic droit)", |ui| {
        ui.add(egui::Slider::new(&mut f.long_press_ms, 250..=900).suffix(" ms"));
    });
    row(ui, "Délai du double toucher", |ui| {
        ui.add(egui::Slider::new(&mut f.double_tap_ms, 150..=500).suffix(" ms"));
    });
    row(ui, "Taille du joystick", |ui| {
        ui.add(egui::Slider::new(&mut f.stick_radius, 36.0..=90.0).suffix(" pt"));
    });
    row(ui, "Joystick gauche", |ui| {
        ui.radio_value(&mut f.stick_steers, false, "Pas de côté");
        ui.radio_value(&mut f.stick_steers, true, "Pivoter");
    });
    hint(ui, "Pivoter tourne le personnage et la caméra. Pas de côté déplace le personnage latéralement. Les déplacements avant et arrière restent identiques.");
    hint(ui, "Maintiens Saut, puis glisse vers une vue sur l’arc intérieur ou une fenêtre sur l’arc extérieur et relâche. Maintiens un autre bouton pour afficher son rôle.");
    hint(ui, "En jeu, touche pour sélectionner, touche deux fois ou maintiens pour interagir ou attaquer. Glisse pour regarder et pince pour zoomer. Dans une fenêtre, maintiens pour un clic droit, glisse pour déplacer un objet et défile à deux doigts.");
}

/// Every binding a controller button can take, for the picker.
fn choices() -> Vec<PadBinding> {
    let mut v = vec![
        PadBinding::None,
        PadBinding::Special(Special::Interact),
        PadBinding::Special(Special::RadialMenu),
        PadBinding::Special(Special::VirtualCursor),
        PadBinding::Special(Special::InillaMenu),
        PadBinding::Special(Special::ToggleTouchHud),
    ];
    v.extend(crate::inilla::synth::command_names().map(|(n, _)| PadBinding::cmd(n)));
    v
}

fn controller(ui: &mut egui::Ui, k: &mut Inilla, pad: &PadHud) {
    match &pad.name {
        Some(n) => ui.label(
            egui::RichText::new(format!("Manette connectée : {n}")).color(egui::Color32::LIGHT_GREEN),
        ),
        None => ui.label(
            "Aucune manette. Connecte-la dans Réglages → Bluetooth ou branche une Backbone.",
        ),
    };
    let p = &mut k.pad;
    row(ui, "Zone morte", |ui| {
        ui.add(egui::Slider::new(&mut p.stick_deadzone, 0.05..=0.4).step_by(0.01));
    });
    row(ui, "Seuil des gâchettes", |ui| {
        ui.add(egui::Slider::new(&mut p.trigger_threshold, 0.1..=0.9).step_by(0.05));
    });
    row(ui, "Vitesse de rotation", |ui| {
        ui.add(egui::Slider::new(&mut p.look_yaw_speed, 60.0..=480.0).suffix(" °/s"));
    });
    row(ui, "Vitesse verticale", |ui| {
        ui.add(egui::Slider::new(&mut p.look_pitch_speed, 30.0..=300.0).suffix(" °/s"));
    });
    row(ui, "Courbe de réponse", |ui| {
        ui.add(egui::Slider::new(&mut p.look_curve, 1.0..=3.0).step_by(0.1));
    });
    ui.checkbox(&mut p.invert_y, "Inverser l’axe vertical");
    ui.checkbox(
        &mut k.settings.controller_hotkeys,
        "Afficher les touches sur les barres d’action",
    );
    ui.checkbox(
        &mut k.settings.controller_bar,
        "Afficher la barre de manette en bas",
    );
    hint(
        ui,
        "Chaque bouton affiche sa combinaison. Maintiens une gâchette pour éclairer la barre correspondante. LT active celle en bas à gauche, RT celle en bas à droite et LT+RT celle de droite.",
    );
    let p = &mut k.pad;
    row(ui, "Vitesse du curseur", |ui| {
        ui.add(egui::Slider::new(&mut p.cursor_speed, 300.0..=2000.0).suffix(" pt/s"));
    });
    ui.checkbox(
        &mut p.swap_confirm,
        "Valider avec B et annuler avec A (Nintendo)",
    );
    ui.checkbox(
        &mut p.auto_cursor,
        "Activer le curseur pour le butin, les marchands et les quêtes",
    );
    ui.separator();
    ui.label(egui::RichText::new("Affectation des touches").strong());
    hint(ui, "Maintiens LT, RT ou les deux pour changer de barre et accéder à 32 raccourcis. LT active la barre en bas à gauche, RT celle en bas à droite et LT+RT celle de droite. Glisse tes sorts sur ces barres.");
    let all = choices();
    let glyphs = pad.glyphs;
    egui::Grid::new("pad-map")
        .striped(true)
        .min_col_width(120.0)
        .show(ui, |ui| {
            ui.label("");
            for l in Layer::ALL {
                ui.label(egui::RichText::new(l.label()).strong().color(GOLD));
            }
            ui.end_row();
            let buttons = [
                PadButton::A,
                PadButton::B,
                PadButton::X,
                PadButton::Y,
                PadButton::Up,
                PadButton::Right,
                PadButton::Down,
                PadButton::Left,
                PadButton::LB,
                PadButton::RB,
                PadButton::L3,
                PadButton::R3,
                PadButton::Menu,
                PadButton::Options,
            ];
            for b in buttons {
                ui.label(egui::RichText::new(b.glyph(glyphs)).size(18.0));
                for l in Layer::ALL {
                    let current = p.binding(l, b).clone();
                    let mut pick = current.clone();
                    egui::ComboBox::from_id_salt((
                        "padmap",
                        l.label(),
                        b.glyph(Default::default()),
                    ))
                    .selected_text(super::fr(&current.label()).to_owned())
                    .width(140.0)
                    .height(360.0)
                    .show_ui(ui, |ui| {
                        for c in &all {
                            ui.selectable_value(&mut pick, c.clone(), super::fr(&c.label()).to_owned());
                        }
                    });
                    if pick != current {
                        p.set_binding(l, b, pick);
                    }
                }
                ui.end_row();
            }
        });
    if ui.button("Réinitialiser la manette").clicked() {
        *p = PadProfile::default();
    }
}

fn audio(ui: &mut egui::Ui, k: &mut Inilla) {
    let s = &mut k.settings;
    ui.checkbox(
        &mut s.mix_with_other_audio,
        "Continuer la lecture audio des autres applications",
    );
    ui.checkbox(
        &mut s.ignore_silent_switch,
        "Jouer les sons même en mode silencieux",
    );
    hint(
        ui,
        "Règle les volumes, la musique et l’ambiance dans les options audio du jeu.",
    );
}

fn debug(ui: &mut egui::Ui, overlay: &mut Overlay, k: &mut Inilla) {
    let d = &mut k.settings.debug;
    let was = d.remote_console;
    ui.checkbox(&mut d.remote_console, "Console à distance sur le réseau local");
    if d.remote_console && !was && d.console_token.is_empty() {
        d.console_token = crate::inilla::console::new_token();
    }
    if d.remote_console {
        let port = d.console_port;
        for ip in crate::inilla::console::local_addresses() {
            ui.label(
                egui::RichText::new(format!("http://{ip}:{port}/?token={}", d.console_token))
                    .monospace()
                    .color(GOLD),
            );
        }
        hint(ui, "Ouvre cette adresse sur un ordinateur connecté au même Wi-Fi pour accéder aux journaux, à Lua, aux commandes, aux captures et à benilla-config. Toute personne ayant cette adresse peut contrôler le jeu. Désactive la console après usage.");
        ui.horizontal(|ui| {
            if ui.button("Copier l’adresse").clicked() {
                if let Some(ip) = crate::inilla::console::local_addresses().first() {
                    inilla_platform::pasteboard::set(&format!(
                        "http://{ip}:{port}/?token={}",
                        d.console_token
                    ));
                    overlay.toast("Adresse copiée");
                }
            }
            if ui.button("Nouveau jeton").clicked() {
                d.console_token = crate::inilla::console::new_token();
            }
        });
    }
    ui.checkbox(
        &mut d.log_to_file,
        "Enregistrer la session (Fichiers → iNilla → benilla-config → Diagnostics)",
    );
    ui.checkbox(&mut d.perf_overlay, "Afficher les images/s, la mémoire et la chauffe");
    ui.checkbox(&mut d.show_touch_zones, "Afficher les zones tactiles");
    ui.horizontal(|ui| {
        if ui
            .add(egui::Button::new("Voir le journal de session").min_size(egui::vec2(180.0, 44.0)))
            .clicked()
        {
            overlay.panel = Some(Panel::Logs);
        }
        if ui.button("Données du jeu…").clicked() {
            overlay.panel = Some(Panel::Setup);
        }
    });
}

fn about(ui: &mut egui::Ui, k: &mut Inilla, data: &DataState, build: &BuildId) {
    ui.label(
        egui::RichText::new("iNilla — benilla pour iPhone")
            .strong()
            .color(GOLD),
    );
    ui.label(format!(
        "Version {} ({}, {})",
        build.short, build.date, build.profile
    ));
    ui.label(inilla_platform::device::describe());
    ui.label(format!(
        "Données : {} archives, {:.1} Go{}",
        data.status.present.len(),
        data.status.total_bytes() as f64 / 1e9,
        data.dir
            .as_ref()
            .map(|d| format!(" dans {}", d.display()))
            .unwrap_or_default()
    ));
    hint(ui, "iNilla est la version iOS de benilla, un client indépendant de World of Warcraft 1.12.1 écrit en Rust (github.com/samwhosung/benilla). Aucun contenu de Blizzard n’est fourni. Projet sans affiliation avec Blizzard Entertainment.");
    ui.add_space(12.0);
    if ui
        .button(egui::RichText::new("Réinitialiser tous les réglages iNilla").color(egui::Color32::LIGHT_RED))
        .clicked()
    {
        k.settings = Default::default();
        k.settings.setup_done = true;
        k.layout = default_layout();
        k.pad = PadProfile::default();
    }
}
