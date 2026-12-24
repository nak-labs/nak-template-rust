#![no_std]
#![no_main]

use nak_sdk::{DISABLED_ID, Frame, Style, Ui, Variant, icon, id, nak_main};

const MINUS: u64 = id("minus");
const PLUS: u64 = id("plus");
const RESET: u64 = id("reset");

struct App {
    count: i32,
}

fn render(frame: &Frame, ui: &mut Ui, app: &mut App) {
    match frame.clicked_id() {
        MINUS => app.count -= 1,
        PLUS => app.count += 1,
        RESET => app.count = 0,
        _ => {}
    }

    let palette = ui.palette;
    let root = Style::new().pad(24).gap(16).bg(palette.bg);
    ui.container(root, |ui| {
        ui.text(Style::new().font_size(24), "My App");
        let panel = ui.style_panel().pad(24).gap(16);
        ui.container(panel, |ui| {
            ui.text(Style::new().font_size(24), app.count);
            ui.row(Style::new().center_cross().gap(8), |ui| {
                ui.icon_button(MINUS, icon::MINUS, Variant::Secondary);
                ui.icon_button(PLUS, icon::PLUS, Variant::Primary);
                let reset = if app.count == 0 { DISABLED_ID } else { RESET };
                ui.button(reset, "Reset", Variant::Ghost);
            });
        });
    });
}

nak_main!(render, state: App = App { count: 0 }, title = "My App");
