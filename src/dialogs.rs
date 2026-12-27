/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Pop-ups that web pages can ask for: `alert()`, `confirm()`, `prompt()`,
//! `<select>` dropdowns and permission requests.
//!
//! Each one is drawn with egui on top of the page. When the user answers, we
//! pass the answer back to Servo through the request object it gave us.
//!
//! Not implemented yet (nice intern projects!): file pickers (`<input type=file>`),
//! color pickers, right-click context menus. Servo automatically cancels those
//! when we drop the request, so pages keep working.

use egui::{Align2, Color32, Id, Key, Modal, RichText};
use servo::{
    EmbedderControl, EmbedderControlId, PermissionRequest, SelectElement,
    SelectElementOptionOrOptgroup, SimpleDialog, WebViewId,
};
use url::Url;

enum DialogKind {
    Simple {
        dialog: SimpleDialog,
        prompt_text: String,
    },
    /// `armed` becomes true once all mouse buttons are up, so that the click which
    /// opened the dropdown can't immediately close it again.
    Select { select: SelectElement, armed: bool },
    Permission {
        request: PermissionRequest,
        /// Origin of the tab's page when the request arrived. `None` if it has no web origin.
        origin: Option<String>,
    },
}

pub struct Dialog {
    webview_id: WebViewId,
    control_id: Option<EmbedderControlId>,
    kind: DialogKind,
}

/// All open dialogs. Only those belonging to the active tab are shown.
#[derive(Default)]
pub struct Dialogs {
    open: Vec<Dialog>,
}

impl Dialogs {
    /// Handle a UI request from a page. Returns `false` if we don't support it
    /// (the request is then dropped, which tells Servo to cancel it).
    pub fn show_control(&mut self, webview_id: WebViewId, control: EmbedderControl) -> bool {
        let control_id = Some(control.id());
        let kind = match control {
            EmbedderControl::SimpleDialog(dialog) => {
                let prompt_text = match &dialog {
                    SimpleDialog::Prompt(prompt) => prompt.current_value().to_string(),
                    _ => String::new(),
                };
                DialogKind::Simple {
                    dialog,
                    prompt_text,
                }
            }
            EmbedderControl::SelectElement(select) => DialogKind::Select {
                select,
                armed: false,
            },
            _ => return false,
        };
        self.open.push(Dialog {
            webview_id,
            control_id,
            kind,
        });
        true
    }

    pub fn show_permission(
        &mut self,
        webview_id: WebViewId,
        page_url: Option<Url>,
        request: PermissionRequest,
    ) {
        let origin = page_url.as_ref().and_then(web_origin);
        self.open.push(Dialog {
            webview_id,
            control_id: None,
            kind: DialogKind::Permission { request, origin },
        });
    }

    /// Servo no longer needs this control (e.g. the page navigated away).
    pub fn hide_control(&mut self, control_id: EmbedderControlId) {
        log::debug!("Servo asked to hide control {control_id:?}");
        self.open
            .retain(|dialog| dialog.control_id != Some(control_id));
    }

    /// Close every dialog belonging to a tab (used when the tab is closed).
    pub fn close_all_for(&mut self, webview_id: WebViewId) {
        self.open.retain(|dialog| dialog.webview_id != webview_id);
    }

    /// Is a dialog showing for this tab? While it is, mouse and keyboard input go
    /// to the dialog rather than the page.
    pub fn is_showing_for(&self, webview_id: WebViewId) -> bool {
        self.open
            .iter()
            .any(|dialog| dialog.webview_id == webview_id)
    }

    /// Draw the first dialog of the active tab. `page_rect` is where the page is drawn.
    pub fn ui(&mut self, ui: &mut egui::Ui, active: WebViewId, page_rect: egui::Rect) {
        let Some(index) = self.open.iter().position(|d| d.webview_id == active) else {
            return;
        };
        let outcome = match &mut self.open[index].kind {
            DialogKind::Simple {
                dialog,
                prompt_text,
            } => simple_dialog_ui(ui, dialog, prompt_text),
            DialogKind::Select { select, armed } => select_ui(ui, select, armed, page_rect),
            DialogKind::Permission { request, origin } => {
                permission_ui(ui, request, origin.as_deref())
            }
        };
        match outcome {
            Outcome::Open => {}
            Outcome::Confirm => finish(self.open.remove(index), true),
            Outcome::Dismiss => finish(self.open.remove(index), false),
        }
    }
}

enum Outcome {
    /// The user hasn't answered yet.
    Open,
    Confirm,
    Dismiss,
}

/// Send the user's answer back to the page.
fn finish(dialog: Dialog, confirmed: bool) {
    log::debug!("Dialog closed (confirmed: {confirmed})");
    match dialog.kind {
        DialogKind::Simple {
            dialog,
            prompt_text,
        } => match dialog {
            SimpleDialog::Alert(alert) => alert.confirm(),
            SimpleDialog::Confirm(confirm) if confirmed => confirm.confirm(),
            SimpleDialog::Confirm(confirm) => confirm.dismiss(),
            SimpleDialog::Prompt(mut prompt) if confirmed => {
                prompt.set_current_value(&prompt_text);
                prompt.confirm();
            }
            SimpleDialog::Prompt(prompt) => prompt.dismiss(),
        },
        DialogKind::Select { select, .. } => select.submit(),
        DialogKind::Permission { request, .. } if confirmed => request.allow(),
        DialogKind::Permission { request, .. } => request.deny(),
    }
}

fn simple_dialog_ui(ui: &mut egui::Ui, dialog: &SimpleDialog, prompt_text: &mut String) -> Outcome {
    let (message, has_cancel, is_prompt) = match dialog {
        SimpleDialog::Alert(alert) => (alert.message().to_string(), false, false),
        SimpleDialog::Confirm(confirm) => (confirm.message().to_string(), true, false),
        SimpleDialog::Prompt(prompt) => (prompt.message().to_string(), true, true),
    };

    let mut outcome = Outcome::Open;
    Modal::new(Id::new("page_dialog")).show(ui.ctx(), |ui| {
        ui.set_max_width(420.0);
        // Make it obvious that this text comes from the web page, not the browser.
        ui.label(
            RichText::new("This page says:")
                .small()
                .color(Color32::GRAY),
        );
        ui.add_space(4.0);
        ui.label(&message);
        ui.add_space(8.0);
        if is_prompt {
            ui.text_edit_singleline(prompt_text).request_focus();
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                outcome = Outcome::Confirm;
            }
            if has_cancel
                && (ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(Key::Escape)))
            {
                outcome = Outcome::Dismiss;
            }
        });
    });
    outcome
}

fn select_ui(
    ui: &mut egui::Ui,
    select: &mut SelectElement,
    armed: &mut bool,
    page_rect: egui::Rect,
) -> Outcome {
    // Place the dropdown just below the <select> element. Servo gives its position
    // in device pixels relative to the page; egui works in logical pixels.
    let scale = ui.ctx().pixels_per_point();
    let position = select.position();
    let anchor = egui::pos2(
        page_rect.left() + position.min.x as f32 / scale,
        page_rect.top() + position.max.y as f32 / scale,
    );
    let min_width = position.width() as f32 / scale;

    let mut selected = select.selected_options();
    let multiple = select.allow_select_multiple();
    let mut outcome = Outcome::Open;

    let area = egui::Area::new(Id::new("select_dropdown"))
        .fixed_pos(anchor)
        .pivot(Align2::LEFT_TOP);
    let modal = Modal::new(Id::new("select_modal"))
        .area(area)
        .backdrop_color(Color32::TRANSPARENT)
        .show(ui.ctx(), |ui| {
            ui.set_min_width(min_width.max(120.0));
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| {
                    let mut option_row =
                        |ui: &mut egui::Ui, option: &servo::SelectElementOption, indent: bool| {
                            let label = if indent {
                                format!("    {}", option.label)
                            } else {
                                option.label.clone()
                            };
                            let is_selected = selected.contains(&option.id);
                            let response = ui.add_enabled(
                                !option.is_disabled,
                                egui::Button::selectable(is_selected, label),
                            );
                            if response.clicked() {
                                if multiple {
                                    if is_selected {
                                        selected.retain(|id| *id != option.id);
                                    } else {
                                        selected.push(option.id);
                                    }
                                } else {
                                    selected = vec![option.id];
                                    outcome = Outcome::Confirm;
                                }
                            }
                        };
                    for item in select.options() {
                        match item {
                            SelectElementOptionOrOptgroup::Option(option) => {
                                option_row(ui, option, false)
                            }
                            SelectElementOptionOrOptgroup::Optgroup { label, options } => {
                                ui.label(RichText::new(label).strong());
                                for option in options {
                                    option_row(ui, option, true);
                                }
                            }
                        }
                    }
                });
        });
    // Clicking outside the dropdown (or pressing Escape) closes it.
    if (*armed && modal.backdrop_response.clicked()) || ui.input(|i| i.key_pressed(Key::Escape)) {
        outcome = Outcome::Confirm;
    }
    if ui.input(|i| !i.pointer.any_down()) {
        *armed = true;
    }
    select.select(selected);
    outcome
}

/// The origin (scheme, host and non-default port) of a web page. Returns `None` for
/// anything else (`file:`, `data:`, `about:`, `browser:`...), so none is made up.
fn web_origin(url: &Url) -> Option<String> {
    if matches!(url.scheme(), "http" | "https") {
        Some(url.origin().ascii_serialization())
    } else {
        None
    }
}

fn permission_ui(ui: &mut egui::Ui, request: &PermissionRequest, origin: Option<&str>) -> Outcome {
    let mut outcome = Outcome::Open;
    Modal::new(Id::new("permission_dialog")).show(ui.ctx(), |ui| {
        ui.set_max_width(420.0);
        ui.heading("Permission request");
        ui.add_space(6.0);
        ui.label(format!("Website: {}", origin.unwrap_or("unknown")));
        ui.label(format!("This page wants to use: {:?}", request.feature()));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Allow").clicked() {
                outcome = Outcome::Confirm;
            }
            if ui.button("Deny").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                outcome = Outcome::Dismiss;
            }
        });
    });
    outcome
}

#[cfg(test)]
mod tests {
    use super::web_origin;
    use url::Url;

    fn origin(url: &str) -> Option<String> {
        web_origin(&Url::parse(url).expect("test URL should parse"))
    }

    #[test]
    fn web_pages_show_only_their_origin() {
        assert_eq!(
            origin("https://user:secret@example.com:443/a/b?q=1#top").as_deref(),
            Some("https://example.com")
        );
        assert_eq!(
            origin("http://localhost:8000/test.html").as_deref(),
            Some("http://localhost:8000")
        );
        assert_eq!(
            origin("https://b\u{fc}cher.example/").as_deref(),
            Some("https://xn--bcher-kva.example")
        );
    }

    #[test]
    fn other_schemes_have_no_origin() {
        for url in [
            "about:blank",
            "browser:newtab",
            "data:text/html,hello",
            "file:///tmp/page.html",
            "blob:https://example.com/1234",
        ] {
            assert_eq!(origin(url), None, "{url}");
        }
    }
}
