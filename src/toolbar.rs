/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! The browser's own user interface: the tab strip and the navigation bar.
//!
//! It is drawn with [egui](https://www.egui.rs/), an easy "immediate mode" GUI
//! library: every frame, [`show`] is called and simply draws the current state.
//! Instead of changing anything itself, it returns a list of [`UiAction`]s
//! (e.g. "go back", "open a new tab") that `browser.rs` then carries out.
//!
//! That means you can restyle or rearrange the toolbar here without touching
//! any web-engine code.

use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Button, Color32, CornerRadius, Frame, Id, Key, Margin, RichText, Vec2};

/// What the user asked for by clicking or typing in the toolbar.
#[derive(Debug, Clone, PartialEq)]
pub enum UiAction {
    Back,
    Forward,
    Reload,
    Home,
    /// Load whatever was typed in the address bar.
    Navigate(String),
    NewTab,
    ActivateTab(usize),
    CloseTab(usize),
}

/// A read-only snapshot of the browser state that the toolbar displays.
pub struct ToolbarModel {
    pub tabs: Vec<TabInfo>,
    pub active_tab: usize,
    /// URL of the active tab. Empty for the start page.
    pub url: String,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub loading: bool,
}

pub struct TabInfo {
    pub title: String,
    pub loading: bool,
}

/// State that belongs to the toolbar itself and survives between frames.
#[derive(Default)]
pub struct ToolbarState {
    /// The text in the address bar.
    pub location: String,
    /// True while the user is editing the address bar, so that we don't overwrite
    /// their typing with the page URL.
    pub location_dirty: bool,
    /// Set this to move keyboard focus to the address bar on the next frame.
    pub focus_location: bool,
    /// Height of the toolbar (in logical pixels) as of the last frame. The web page
    /// is drawn below it.
    pub height: f32,
}

const LOCATION_ID: &str = "location_bar";
const TAB_WIDTH: f32 = 150.0;

/// Draw the toolbar and return what the user clicked/typed.
pub fn show(ui: &mut egui::Ui, model: &ToolbarModel, state: &mut ToolbarState) -> Vec<UiAction> {
    let mut actions = Vec::new();

    // Keep the address bar in sync with the page, unless the user is typing in it.
    if !state.location_dirty {
        state.location = model.url.clone();
    }

    let bar_color = ui.visuals().panel_fill;
    let panel = egui::Panel::top("toolbar")
        .resizable(false)
        .frame(
            Frame::new()
                .fill(bar_color)
                .inner_margin(Margin::symmetric(8, 6)),
        )
        .show_inside(ui, |ui| {
            tab_strip(ui, model, &mut actions);
            ui.add_space(6.0);
            navigation_bar(ui, model, state, &mut actions);
        });
    state.height = panel.response.rect.max.y;

    actions
}

fn tab_strip(ui: &mut egui::Ui, model: &ToolbarModel, actions: &mut Vec<UiAction>) {
    egui::ScrollArea::horizontal()
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (index, tab) in model.tabs.iter().enumerate() {
                    browser_tab(ui, index, tab, index == model.active_tab, actions);
                }
                if ui
                    .add(Button::new(RichText::new("+").size(18.0)).frame(false))
                    .on_hover_text("New tab (Ctrl+T)")
                    .clicked()
                {
                    actions.push(UiAction::NewTab);
                }
            });
        });
}

fn browser_tab(
    ui: &mut egui::Ui,
    index: usize,
    tab: &TabInfo,
    active: bool,
    actions: &mut Vec<UiAction>,
) {
    let fill = if active {
        ui.visuals().extreme_bg_color
    } else {
        ui.visuals().faint_bg_color
    };
    Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if tab.loading {
                    ui.add(egui::Spinner::new().size(12.0));
                }
                let title = Button::selectable(active, truncate(&tab.title, 22))
                    .frame(false)
                    .min_size(Vec2::new(TAB_WIDTH, 22.0));
                let response = ui.add(title).on_hover_text(&tab.title);
                if response.clicked() {
                    actions.push(UiAction::ActivateTab(index));
                }
                if response.middle_clicked() {
                    actions.push(UiAction::CloseTab(index));
                }
                if ui
                    .add(Button::new("×").frame(false).min_size(Vec2::splat(20.0)))
                    .on_hover_text("Close tab (Ctrl+W)")
                    .clicked()
                {
                    actions.push(UiAction::CloseTab(index));
                }
            });
        });
}

fn navigation_bar(
    ui: &mut egui::Ui,
    model: &ToolbarModel,
    state: &mut ToolbarState,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal(|ui| {
        let nav_button = |text: &str| {
            Button::new(RichText::new(text).size(16.0))
                .min_size(Vec2::splat(28.0))
                .frame(false)
        };

        if ui
            .add_enabled(model.can_go_back, nav_button("⏴"))
            .on_hover_text("Back")
            .clicked()
        {
            actions.push(UiAction::Back);
        }
        if ui
            .add_enabled(model.can_go_forward, nav_button("⏵"))
            .on_hover_text("Forward")
            .clicked()
        {
            actions.push(UiAction::Forward);
        }
        if ui
            .add(nav_button("↻"))
            .on_hover_text("Reload (Ctrl+R)")
            .clicked()
        {
            actions.push(UiAction::Reload);
        }
        if ui.add(nav_button("🏠")).on_hover_text("Home").clicked() {
            actions.push(UiAction::Home);
        }

        // A padlock tells the user the connection is encrypted (HTTPS).
        if model.url.starts_with("https://") && !state.location_dirty {
            ui.label(RichText::new("🔒").size(15.0))
                .on_hover_text("Secure connection (HTTPS)");
        }

        // Rounded, pill-shaped address bar.
        let widgets = &mut ui.visuals_mut().widgets;
        for widget in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            widget.corner_radius = CornerRadius::same(14);
        }
        ui.visuals_mut().selection.stroke.width = 1.0;

        // The address bar fills the rest of the row.
        let id = Id::new(LOCATION_ID);
        let field = egui::TextEdit::singleline(&mut state.location)
            .id(id)
            .hint_text("Search or enter a web address")
            .margin(Margin::symmetric(10, 6))
            .desired_width(f32::INFINITY);
        let response = ui.add(field);

        if response.changed() {
            state.location_dirty = true;
        }

        if std::mem::take(&mut state.focus_location) {
            response.request_focus();
        }

        // Select everything when the address bar gets focus, so typing replaces the URL.
        if response.gained_focus()
            && let Some(mut text_state) = TextEditState::load(ui.ctx(), id)
        {
            let end = state.location.chars().count();
            text_state
                .cursor
                .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(end))));
            text_state.store(ui.ctx(), id);
        }

        if response.lost_focus() {
            if ui.input(|input| input.key_pressed(Key::Enter)) {
                actions.push(UiAction::Navigate(state.location.clone()));
            }
            // Leaving the field (or pressing Escape) shows the page URL again.
            state.location_dirty = false;
        }

        if model.loading {
            ui.painter().line_segment(
                [response.rect.left_bottom(), response.rect.right_bottom()],
                (2.0, Color32::from_rgb(59, 108, 246)),
            );
        }
    });
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() > max_chars {
        let shortened: String = text.chars().take(max_chars - 1).collect();
        format!("{shortened}…")
    } else {
        text.to_string()
    }
}
