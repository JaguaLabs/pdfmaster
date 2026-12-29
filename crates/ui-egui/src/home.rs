//! Home tab: Swiss Minimal Home & File Management for PDFMASTER.

use craft::behavior::IconId;
use craft::theme::variant::Variant;
use craft::ui::buttons::Button;
use craft::ui::contract::{Props as _, Show as _};
use pdfcraft_engine::catalog;

use crate::{PdfCraftApp, panels::human_size};

pub mod folders_ui;

const RECOMMENDED: [&str; 5] = ["organize", "comment", "form", "edit", "protect"];

/// Draw the Home page: left navigation sidebar, search, hero actions, stats cards, and recent files.
pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        app.refresh_pinned(ui.input(|i| i.time));
        app.schedule_pinned_rescan(ui.ctx());
    }

    let p = crate::swiss_theme::SwissPalette::for_ui(ui);
    let mut open_file_clicked = false;
    let mut create_pdf_clicked = false;
    let mut open_recent_path: Option<String> = None;
    let mut remove_recent_path: Option<String> = None;
    let mut select_tool_id: Option<&'static str> = None;
    let mut open_settings = false;

    let search_id = ui.make_persistent_id("swiss_home_search");
    let mut search_query: String = ui.data_mut(|d| d.get_temp::<String>(search_id).unwrap_or_default());
    let tab_id = ui.make_persistent_id("swiss_home_tab");
    let mut active_tab: usize = ui.data_mut(|d| d.get_temp::<usize>(tab_id).unwrap_or(0));

    let avail = ui.available_rect_before_wrap();
    let sidebar_w = 210.0_f32.min(avail.width() * 0.28);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

        // Left Navigation Sidebar
        egui::Frame::new()
            .fill(p.bg_surface)
            .inner_margin(egui::Margin::symmetric(14, 18))
            .stroke(egui::Stroke::new(1.0, p.border))
            .show(ui, |ui| {
                ui.set_width(sidebar_w);
                ui.set_min_height(avail.height());

                ui.label(egui::RichText::new("PDFMASTER").size(16.0).strong().color(p.text_primary));
                ui.add_space(18.0);

                let nav_items = [
                    ("Home", "home", 0usize),
                    ("Recent", "history", 1usize),
                    ("Starred", "star", 2usize),
                    ("Tools", "apps", 3usize),
                ];
                for (label, icon, idx) in nav_items {
                    let selected = active_tab == idx;
                    let variant = if selected { Variant::PRIMARY } else { Variant::GHOST };
                    if Button::new(tl!(label).to_string())
                        .icon(IconId::new(icon))
                        .variant(variant)
                        .show(ui)
                        .clicked()
                    {
                        active_tab = idx;
                    }
                    ui.add_space(4.0);
                }

                ui.add_space((ui.available_height() - 44.0).max(16.0));
                if Button::new(tl!("Settings").to_string())
                    .icon(IconId::new("settings"))
                    .variant(Variant::GHOST)
                    .show(ui)
                    .clicked()
                {
                    open_settings = true;
                }
            });

        // Main Content Area
        egui::Frame::new()
            .fill(p.bg_base)
            .inner_margin(egui::Margin::symmetric(28, 22))
            .show(ui, |ui| {
                ui.set_min_height(avail.height());
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    // Top Search Bar
                    ui.horizontal(|ui| {
                        let search_w = (ui.available_width() - 40.0).max(200.0);
                        ui.add_sized(
                            [search_w, 34.0],
                            egui::TextEdit::singleline(&mut search_query)
                                .hint_text(tl!("Search documents, tools, or text... (Ctrl+K)"))
                                .margin(egui::Margin::symmetric(12, 8)),
                        );
                    });

                    ui.add_space(22.0);

                    // Hero Header + Stats Cards
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(tl!("Good afternoon")).size(24.0).strong().color(p.text_primary));
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(tl!("Manage, edit, and organize your PDF documents."))
                                    .size(13.5)
                                    .color(p.text_secondary),
                            );
                            ui.add_space(14.0);
                            ui.horizontal(|ui| {
                                if Button::new(tl!("Open PDF").to_string())
                                    .icon(IconId::new("folder_open"))
                                    .variant(Variant::PRIMARY)
                                    .show(ui)
                                    .clicked()
                                {
                                    open_file_clicked = true;
                                }
                                ui.add_space(8.0);
                                if Button::new(tl!("Create PDF").to_string())
                                    .icon(IconId::new("add"))
                                    .variant(Variant::SECONDARY)
                                    .show(ui)
                                    .clicked()
                                {
                                    create_pdf_clicked = true;
                                }
                            });
                        });

                        ui.add_space(24.0);

                        // 3 Stat Cards
                        let doc_count = app.recent.len();
                        let stats = [
                            (doc_count.to_string(), tl!("Documents")),
                            ("0".to_string(), tl!("Edited")),
                            (doc_count.min(3).to_string(), tl!("Today")),
                        ];
                        for (val, title) in stats {
                            egui::Frame::new()
                                .fill(p.bg_surface)
                                .stroke(egui::Stroke::new(1.0, p.border))
                                .corner_radius(egui::CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(16, 12))
                                .show(ui, |ui| {
                                    ui.set_min_width(88.0);
                                    ui.label(egui::RichText::new(val).size(20.0).strong().color(p.text_primary));
                                    ui.label(egui::RichText::new(title).size(12.0).color(p.text_secondary));
                                });
                            ui.add_space(8.0);
                        }
                    });

                    ui.add_space(24.0);

                    if active_tab == 3 {
                        // Tools Hub View
                        ui.label(egui::RichText::new(tl!("Tools")).size(16.0).strong().color(p.text_primary));
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            for id in RECOMMENDED {
                                if let Some(g) = catalog::group(id) {
                                    egui::Frame::new()
                                        .fill(p.bg_surface)
                                        .stroke(egui::Stroke::new(1.0, p.border))
                                        .corner_radius(egui::CornerRadius::same(8))
                                        .inner_margin(egui::Margin::symmetric(16, 14))
                                        .show(ui, |ui| {
                                            ui.set_min_width(160.0);
                                            if ui
                                                .add(
                                                    egui::Button::new(egui::RichText::new(tl!(g.label)).size(14.0).strong().color(p.text_primary))
                                                        .fill(egui::Color32::TRANSPARENT)
                                                        .stroke(egui::Stroke::NONE),
                                                )
                                                .clicked()
                                            {
                                                select_tool_id = Some(g.id);
                                            }
                                        });
                                }
                            }
                        });
                    } else {
                        // Recent Files Table
                        ui.horizontal(|ui| {
                            for (label, idx) in [("Recent", 0usize), ("Starred", 2usize)] {
                                let is_sel = active_tab == idx || (active_tab == 1 && idx == 0);
                                let col = if is_sel { p.accent } else { p.text_secondary };
                                if ui
                                    .add(
                                        egui::Button::new(egui::RichText::new(tl!(label)).size(13.5).strong().color(col))
                                            .fill(egui::Color32::TRANSPARENT)
                                            .stroke(egui::Stroke::NONE),
                                    )
                                    .clicked()
                                {
                                    active_tab = idx;
                                }
                                ui.add_space(12.0);
                            }
                        });
                        ui.separator();
                        ui.add_space(8.0);

                        let q = search_query.to_lowercase();
                        let filtered: Vec<_> = app
                            .recent
                            .iter()
                            .filter(|r| q.is_empty() || r.name.to_lowercase().contains(&q))
                            .collect();

                        if filtered.is_empty() {
                            ui.add_space(16.0);
                            ui.label(egui::RichText::new(tl!("No recent documents yet. Click 'Open PDF' to get started.")).color(p.text_muted));
                        } else {
                            // Table Header
                            ui.horizontal(|ui| {
                                ui.set_min_height(26.0);
                                ui.label(egui::RichText::new(tl!("Name")).size(12.0).color(p.text_muted));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.add_space(40.0);
                                    ui.label(egui::RichText::new(tl!("Size")).size(12.0).color(p.text_muted));
                                    ui.add_space(32.0);
                                    ui.label(egui::RichText::new(tl!("Pages")).size(12.0).color(p.text_muted));
                                });
                            });
                            ui.separator();

                            for r in filtered {
                                ui.horizontal(|ui| {
                                    ui.set_min_height(36.0);
                                    if ui
                                        .add(
                                            egui::Button::new(egui::RichText::new(&r.name).size(13.5).color(p.text_primary))
                                                .fill(egui::Color32::TRANSPARENT)
                                                .stroke(egui::Stroke::NONE),
                                        )
                                        .clicked()
                                    {
                                        open_recent_path = Some(r.path.clone());
                                    }
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(egui::RichText::new("×").color(p.text_muted))
                                                    .fill(egui::Color32::TRANSPARENT)
                                                    .stroke(egui::Stroke::NONE),
                                            )
                                            .clicked()
                                        {
                                            remove_recent_path = Some(r.path.clone());
                                        }
                                        ui.add_space(16.0);
                                        ui.label(egui::RichText::new(human_size(r.size)).size(12.5).color(p.text_secondary));
                                        ui.add_space(32.0);
                                        ui.label(egui::RichText::new(format!("{} p", r.pages)).size(12.5).color(p.text_secondary));
                                    });
                                });
                                ui.separator();
                            }
                        }
                    }
                });
            });
    });

    ui.data_mut(|d| {
        d.insert_temp(search_id, search_query);
        d.insert_temp(tab_id, active_tab);
    });

    if open_file_clicked {
        app.open_dialog();
    }
    if create_pdf_clicked {
        app.execute(ui.ctx(), "file.new_blank");
    }
    if let Some(path) = open_recent_path {
        app.open_recent(&path);
    }
    if let Some(path) = remove_recent_path {
        app.recent.retain(|r| r.path != path);
    }
    if let Some(id) = select_tool_id {
        app.select_tool(ui.ctx(), id);
    }
    if open_settings {
        app.execute(ui.ctx(), "app.preferences");
    }
}
