//! Shared chrome for the small floating dialogs (Properties, Compress, History, Help, ...).
//!
//! Every dialog goes through [`show`], so they all get the same frame, title bar and shadow,
//! are centred over the application window, and behave as proper modals: a dimmed backdrop
//! sits behind them blocking the rest of the window, clicking that backdrop (or pressing
//! Escape) dismisses the dialog, and pressing Enter triggers its primary action.

use std::sync::Arc;

use egui::epaint::StrokeKind;
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align, Align2, Color32, Context, CornerRadius, FontId, Frame, Galley, Id, Key, Label, Layout,
    Margin, Modal, Rect, Response, RichText, Sense, Stroke, TextEdit, TextStyle, Ui, UiBuilder,
    pos2, vec2,
};

use crate::icons::Icon;
use crate::theme::{self, colors};

const TITLE_H: f32 = 38.0;
const CLOSE_W: f32 = 44.0;
const FOOTER_H: f32 = 56.0;
const BODY_MARGIN_X: i8 = 20;
const BODY_MARGIN_Y: i8 = 14;
const BUTTON_MIN_W: f32 = 88.0;
const BUTTON_H: f32 = 30.0;

/// Corner radius of dialogs and flyouts.
pub const PANEL_RADIUS: u8 = 8;
/// Corner radius of the controls inside them.
pub const CONTROL_RADIUS: u8 = 5;
/// Height of a [`text_field`].
pub const FIELD_H: f32 = 30.0;

/// Width of the label column in [`kv_row`].
pub const LABEL_W: f32 = 104.0;

/// What happened to a dialog shown with [`show`] this frame.
pub struct DialogOutcome {
    /// The title-bar close button was clicked, the dimmed backdrop behind the dialog was
    /// clicked, or Escape was pressed. Callers should treat this exactly like a click on the
    /// dialog's own safe, non-destructive button (its "Cancel" or "Close").
    pub dismissed: bool,
    /// Enter was pressed while this was the topmost dialog. Callers should treat this
    /// exactly like a click on whichever footer button was passed `primary: true`.
    pub confirmed: bool,
}

/// Show a dialog `width` points wide, as a true modal: a dimmed backdrop blocks and darkens
/// the rest of the window behind it so nothing back there can be clicked by accident, and the
/// backdrop itself (as well as Escape) dismisses the dialog without the user needing to find
/// the close button. `content` draws the body (use [`body`], [`footer`] and friends).
///
/// The dialog is centred on the application window. Use a fresh `id` for every opening (see
/// [`session_id`]) so a freshly-reopened dialog always starts in the same state.
pub fn show(
    ctx: &Context,
    id: Id,
    title: &str,
    width: f32,
    content: impl FnOnce(&mut Ui),
) -> DialogOutcome {
    let frame = panel_frame();
    // Read this before `show`, which is where the dialog (and anything it contains, such as a
    // text field) consumes this frame's input.
    let enter_pressed = ctx.input(|i| i.key_pressed(Key::Enter));
    // A focused button is activated by Enter itself (egui `clicked()`), so `confirmed` must not
    // fire as well. Buttons set this flag while drawing; it is read (and reset) once per frame.
    let pass = ctx.cumulative_pass_nr();
    let vp = ctx.viewport_id();
    let button_was_focused = ctx.data_mut(|d| {
        d.insert_temp(Id::unique(("dialog_last_shown_pass", vp)), pass);
        let f = d
            .get_temp::<bool>(Id::unique(("dialog_button_focused", vp)))
            .unwrap_or(false);
        d.insert_temp(Id::unique(("dialog_button_focused", vp)), false);
        // New frame: last frame's button ids become `prev`, `cur` starts empty.
        let (prev, cur): &mut (Vec<Id>, Vec<Id>) =
            d.get_temp_mut_or_default(Id::unique(("dialog_button_ids", vp)));
        *prev = std::mem::take(cur);
        f
    });
    let mut own_close = false;
    // No size seeding: egui draws an Area it has not measured yet as a hidden sizing frame and
    // repaints at once, so the dialog first appears already centred for its real height
    // (a guessed height left tall dialogs off-centre for one frame, then they jumped).
    let size_key = Id::unique(("dialog_last_size", vp, title.to_owned()));
    // `Modal::default_area` already centres the dialog (and, since an anchored area can't be
    // dragged, keeps it there), so no extra positioning is needed here. The fade-in is off: it
    // repaints the whole window (backdrop included) every frame while it runs, which on a
    // second window (vsync off) is visible as flicker.
    let response = Modal::new(id)
        .area(Modal::default_area(id).fade_in(false))
        .frame(frame)
        .backdrop_color(Color32::from_black_alpha(if theme::dark_mode() {
            120
        } else {
            90
        }))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(width);
            if title_bar(ui, title) {
                own_close = true;
            }
            content(ui);
        });
    // Remember the measured size, and re-layout once when it changes.
    let measured = response.response.rect.size();
    let known = ctx.data(|d| d.get_temp::<egui::Vec2>(size_key));
    if known.is_none_or(|k| (k - measured).abs().max_elem() > 0.5) {
        ctx.data_mut(|d| d.insert_temp(size_key, measured));
        ctx.request_repaint();
    }
    DialogOutcome {
        dismissed: own_close || response.should_close(),
        confirmed: enter_pressed && response.is_top_modal && !button_was_focused,
    }
}

/// The rounded, shadowed surface shared by dialogs and flyouts.
pub fn panel_frame() -> Frame {
    Frame::NONE
        .fill(colors::panel_bg())
        .stroke(Stroke::new(1.0, colors::field_border()))
        .corner_radius(CornerRadius::same(PANEL_RADIUS))
        .shadow(egui::epaint::Shadow {
            offset: [0, 6],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(if theme::dark_mode() { 150 } else { 60 }),
        })
}

/// Give check boxes, radio buttons and plain buttons inside a dialog or flyout a visible,
/// rounded outline. Without it they all but vanish into the dark background.
pub fn style_controls(ui: &mut Ui) {
    let outline = if theme::dark_mode() {
        Color32::from_gray(84)
    } else {
        colors::field_border()
    };
    let radius = CornerRadius::same(CONTROL_RADIUS - 1);
    let widgets = &mut ui.visuals_mut().widgets;
    widgets.inactive.bg_stroke = Stroke::new(1.0, outline);
    widgets.inactive.corner_radius = radius;
    widgets.hovered.corner_radius = radius;
    widgets.active.corner_radius = radius;
    let spacing = ui.spacing_mut();
    spacing.button_padding = vec2(10.0, 4.0);
    spacing.interact_size.y = 24.0;
    spacing.icon_width = 16.0;
    spacing.icon_spacing = 8.0;
}

/// One line of text cut off with an ellipsis once it is wider than `max_w`.
pub fn elided(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width(max_w.max(8.0));
    ui.painter().layout_job(job)
}

/// A bordered single-line text field with its text centred vertically.
///
/// `trailing` reserves room at the right end (for a search glass or clear button); the
/// reserved rectangle is returned alongside the response of the text edit.
pub fn text_field(
    ui: &mut Ui,
    id: Id,
    text: &mut String,
    hint: &'static str,
    password: bool,
    width: f32,
    trailing: f32,
) -> (Response, Rect) {
    let (rect, area) = ui.allocate_exact_size(vec2(width, FIELD_H), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let border = if focused {
        colors::accent()
    } else if area.hovered() {
        colors::field_hover_border()
    } else {
        colors::field_border()
    };
    let radius = CornerRadius::same(CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, colors::field_bg());
    ui.painter()
        .rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);

    let edit_rect = Rect::from_min_max(rect.min, pos2(rect.right() - trailing, rect.bottom()));
    // The frame replaces the theme's margin, so the padding has to be part of the frame.
    let row_h = ui.text_style_height(&TextStyle::Body);
    let pad_y = ((FIELD_H - row_h) / 2.0).floor().max(0.0) as i8;
    // A child `Ui`: the space is already allocated above.
    let mut child = ui.new_child(UiBuilder::new().max_rect(edit_rect));
    let response = child.add(
        TextEdit::singleline(text)
            .id(id)
            .password(password)
            .hint_text(RichText::new(hint).color(colors::text_disabled()))
            .frame(Frame::NONE.inner_margin(Margin::symmetric(9, pad_y)))
            .desired_width(edit_rect.width()),
    );
    let trailing_rect = Rect::from_min_max(pos2(edit_rect.right(), rect.top()), rect.max);
    (response, trailing_rect)
}

/// `true` while any modal dialog is on screen. The file list and the global shortcuts must not
/// react to the keyboard then: otherwise Enter would open the selected folder (and Delete,
/// Backspace, ... would run) *behind* the dialog instead of reaching its buttons.
pub fn modal_open(ctx: &Context) -> bool {
    // `show` stamps the pass it ran in. The explorer is drawn before the dialogs, so a dialog
    // shown last pass (or this one) counts as open. This also covers the first frame, where
    // egui's own `top_modal_layer` is still unset.
    let now = ctx.cumulative_pass_nr();
    let key = Id::unique(("dialog_last_shown_pass", ctx.viewport_id()));
    ctx.data(|d| d.get_temp::<u64>(key))
        .is_some_and(|shown| now.saturating_sub(shown) <= 1)
}

/// Id for a dialog shown while `active`. It changes every time the dialog is opened again, so
/// a freshly-reopened dialog is centred and does not carry over any leftover per-id state.
/// Call it every frame (also while the dialog is closed) so the closed state is noticed.
pub fn session_id(ctx: &Context, name: &'static str, active: bool) -> Id {
    // Per window: two windows in one process must not bump each other's serial.
    let vp = ctx.viewport_id();
    let key = Id::unique(("dialog_session", name, vp));
    let serial = ctx.data_mut(|d| {
        let (was_active, serial): &mut (bool, u32) = d.get_temp_mut_or_default(key);
        if active && !*was_active {
            *serial = serial.wrapping_add(1);
        }
        *was_active = active;
        *serial
    });
    Id::unique((name, serial, vp))
}

/// Paints the title strip and returns `true` when the close button was clicked.
fn title_bar(ui: &mut Ui, title: &str) -> bool {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, TITLE_H), Sense::hover());
    let title = elided(
        ui,
        title,
        FontId::proportional(15.0),
        colors::text(),
        w - CLOSE_W - 28.0,
    );
    let painter = ui.painter();
    painter.galley(
        pos2(rect.left() + 20.0, rect.center().y - title.size().y / 2.0),
        title,
        colors::text(),
    );
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, colors::separator()),
    );

    let btn = Rect::from_min_size(
        pos2(rect.right() - CLOSE_W, rect.top()),
        vec2(CLOSE_W, TITLE_H),
    );
    let resp = ui.interact(btn, ui.scope_id().with("dialog_close"), Sense::click());
    let down = resp.is_pointer_button_down_on();
    let painter = ui.painter();
    let glyph = if resp.hovered() || down {
        painter.rect_filled(
            btn,
            // Follow the rounded corner of the dialog.
            CornerRadius {
                ne: PANEL_RADIUS - 1,
                ..CornerRadius::ZERO
            },
            if down {
                colors::close_pressed()
            } else {
                colors::close_hover()
            },
        );
        Color32::WHITE
    } else {
        colors::text()
    };
    let c = btn.center();
    let stroke = Stroke::new(1.2, glyph);
    painter.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], stroke);
    painter.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], stroke);
    resp.clicked()
}

/// Padded content area. Always as wide as the dialog so the footer lines up with it.
pub fn body<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::NONE
        .fill(colors::dialog_body_bg())
        .inner_margin(Margin::symmetric(BODY_MARGIN_X, BODY_MARGIN_Y))
        .show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            style_controls(ui);
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            add(ui)
        })
        .inner
}

/// Bottom button bar. Buttons are laid out right to left: add the primary action first.
pub fn footer(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, FOOTER_H), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius {
            sw: PANEL_RADIUS - 1,
            se: PANEL_RADIUS - 1,
            ..CornerRadius::ZERO
        },
        colors::ribbon_bg(),
    );
    painter.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0, colors::ribbon_border()),
    );
    // The strip is already allocated above, so lay the buttons out in a child `Ui` that does
    // not allocate anything again.
    let mut row = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(vec2(16.0, 0.0)))
            .layout(Layout::right_to_left(Align::Center)),
    );
    row.spacing_mut().item_spacing.x = 8.0;
    add(&mut row);
}

/// A dialog push button. `primary` fills the default button with the accent colour.
pub fn button(ui: &mut Ui, label: &str, primary: bool) -> Response {
    // Wide enough for the label ("Keep both (rename)"), never narrower than the standard size.
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::font(), Color32::PLACEHOLDER)
        .size()
        .x;
    let size = vec2((text_w + 32.0).max(BUTTON_MIN_W), BUTTON_H);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let down = resp.is_pointer_button_down_on();
    let focused = resp.has_focus();
    let vp = ui.ctx().viewport_id();
    if focused {
        ui.data_mut(|d| d.insert_temp(Id::unique(("dialog_button_focused", vp)), true));
    }
    // Is keyboard focus on a *different* dialog button? Then the default (`primary`) button
    // must give up its accent border, otherwise two buttons look selected and the one that
    // Enter would activate is not the one that is highlighted. Button ids are collected per
    // frame (`cur`) and the previous frame's list (`prev`) is used for the lookup.
    let ids_key = Id::unique(("dialog_button_ids", vp));
    // Read before `data_mut`: both take the context lock, so they must not be nested.
    let focused_now = ui.memory(|m| m.focused());
    let other_has_focus = ui.data_mut(|d| {
        let (prev, cur): &mut (Vec<Id>, Vec<Id>) = d.get_temp_mut_or_default(ids_key);
        cur.push(resp.id);
        focused_now.is_some_and(|f| f != resp.id && (prev.contains(&f) || cur.contains(&f)))
    });
    let highlighted = primary && !other_has_focus;
    let (fill, border, width) = if highlighted {
        let fill = if down {
            Color32::from_rgb(0, 88, 160)
        } else if resp.hovered() {
            Color32::from_rgb(22, 128, 216)
        } else {
            Color32::from_rgb(0, 108, 196)
        };
        (fill, colors::accent(), 1.0)
    } else if down {
        (
            colors::btn_pressed_fill(),
            colors::btn_pressed_border(),
            1.0,
        )
    } else if resp.hovered() {
        (colors::btn_hover_fill(), colors::btn_hover_border(), 1.0)
    } else if focused {
        (ui.visuals().widgets.inactive.bg_fill, colors::accent(), 2.0)
    } else {
        (
            ui.visuals().widgets.inactive.bg_fill,
            colors::field_border(),
            1.0,
        )
    };
    let radius = CornerRadius::same(CONTROL_RADIUS);
    let painter = ui.painter();
    painter.rect_filled(rect, radius, fill);
    painter.rect_stroke(rect, radius, Stroke::new(width, border), StrokeKind::Inside);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::font(),
        if highlighted {
            Color32::WHITE
        } else {
            colors::text()
        },
    );
    if primary {
        // Give the default button keyboard focus on the dialog's first frame, so Left/Right/Tab
        // can move from it to the other buttons. The id is fresh for every opening. A text
        // field that already took focus this frame is left alone.
        let key = resp.id.with("autofocus_done");
        let done = ui.data_mut(|d| d.get_temp::<bool>(key).unwrap_or(false));
        if !done && !ui.is_sizing_pass() {
            ui.data_mut(|d| d.insert_temp(key, true));
            if ui.memory(|m| m.focused().is_none()) {
                resp.request_focus();
            }
        }
    }
    resp
}

/// Icon + big name + secondary line, as at the top of a Windows properties sheet.
pub fn header(ui: &mut Ui, icon: Icon, title: &str, subtitle: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        icon.paint(ui.painter(), r, true);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add(
                Label::new(RichText::new(title).size(15.0).color(colors::text()))
                    .wrap()
                    .selectable(true),
            );
            ui.label(RichText::new(subtitle).color(colors::text_secondary()));
        });
    });
}

/// Section caption followed by a hairline that fills the rest of the row.
pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(RichText::new(title).color(colors::accent()));
        let r = ui.available_rect_before_wrap();
        ui.painter().line_segment(
            [pos2(r.left(), r.center().y), pos2(r.right(), r.center().y)],
            Stroke::new(1.0, colors::separator()),
        );
    });
    ui.add_space(2.0);
}

/// A full-width bordered box that visually groups related controls.
pub fn group<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::NONE
        .fill(colors::ribbon_bg())
        .stroke(Stroke::new(1.0, colors::ribbon_border()))
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            add(ui)
        })
        .inner
}

/// `label: value` row with aligned columns. Long values wrap instead of widening the dialog.
pub fn kv_row(ui: &mut Ui, label_w: f32, label: &str, value: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.allocate_ui(vec2(label_w, 0.0), |ui| {
            ui.set_min_width(label_w);
            ui.label(RichText::new(label).color(colors::text_secondary()));
        });
        ui.add(
            Label::new(RichText::new(value).color(colors::text()))
                .wrap()
                .selectable(true),
        );
    });
}
