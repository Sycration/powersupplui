use core::fmt::Write;
use std::f32::MIN;

use embedded_graphics::geometry::Size;
use embedded_graphics::mono_font::{MonoFont, ascii};
use embedded_graphics::pixelcolor::{Rgb565, RgbColor};
use embedded_graphics::prelude::Point;
use embedded_graphics_simulator::sdl2::MouseButton;
use embedded_graphics_simulator::{
    OutputSettingsBuilder, SimulatorDisplay, SimulatorEvent, Window,
};
use kolibri_embedded_gui::button::Button;
use kolibri_embedded_gui::iconbutton::IconButton;
use kolibri_embedded_gui::icons::size12px::actions;
use kolibri_embedded_gui::icons::size12px::navigation;
use kolibri_embedded_gui::label::Label;
use kolibri_embedded_gui::plot::{
    GridOptions, PanState, Plot, RangeLabelOptions, TickOptions, TickSide, TickStrategy, Viewport,
};
use kolibri_embedded_gui::spacer::Spacer;
use kolibri_embedded_gui::style::{Spacing, Style};
use kolibri_embedded_gui::ui::{Interaction, Ui};
use rand::{random, random_range};
use std::f32::consts::PI;

const MIN_VOLTAGE: f32 = 0.8;
const MAX_VOLTAGE: f32 = 36.0;

#[derive(Clone, Copy)]

enum Entry {
    Voltage,
    CurrentLimit,
}
#[derive(Clone, Copy)]

enum Chart {
    MeasuredVoltage,
    CurrentDraw,
}
#[derive(Clone, Copy)]
enum Page {
    Home,
    EnterNum(Entry, usize),
    Chart(Chart, usize),
}

fn main() -> Result<(), core::convert::Infallible> {
    let mut display = SimulatorDisplay::<Rgb565>::new(Size::new(128, 64));

    let output_settings = OutputSettingsBuilder::new().scale(3).build();
    let mut window = Window::new("Power Supply", &output_settings);

    let mut mouse_down = false;
    let mut last_down = false;
    let mut location = Point::new(0, 0);

    let mut page = Page::Home;

    let mut voltages = [0.8f32, 0.9, 1.0, 1.1];
    let mut current_limits = [1.1f32, 1.2, 1.3, 1.4];

    let mut measured_voltages = [[0.0f32; 64]; 4];
    let mut current_draws = [[0.0f32; 64]; 4];

    let mut input_string: heapless::String<5> = heapless::String::new();
    let mut orig_string: heapless::String<5> = heapless::String::new();

    let mut pan = PanState {
        x: 0.0,
        y: 0.0,
        drag_start: None,
    };
    let now = std::time::Instant::now();

    let mut samp_ct = 0;

    let viewport_options = [
        Viewport::FitAll,
        Viewport::FitLast(48),
        Viewport::FitLast(32),
        Viewport::FitLast(16),
        Viewport::FitLast(8),
    ];
    let mut viewport = 0;

    let tick_options = TickOptions {
        strategy: TickStrategy::StepPattern,
        height: 2,
        show_minor: true,
        minor_height: 1,
        dim_minor: true,
        major_every: 0,
        min_distance_px: 5.0,
        side: TickSide::Center,
        grid: GridOptions::Off,
    };

    'outer: loop {
        let mut ui = Ui::new_fullscreen(
            &mut display,
            Style {
                background_color: Rgb565::BLACK,
                border_color: Rgb565::WHITE,
                primary_color: Rgb565::WHITE,
                secondary_color: Rgb565::WHITE,
                icon_color: Rgb565::WHITE,
                default_widget_height: 0,
                border_width: 1,
                default_font: ascii::FONT_4X6,
                spacing: Spacing {
                    item_spacing: Size {
                        width: 0,
                        height: 0,
                    },
                    button_padding: Size {
                        width: 1,
                        height: 0,
                    },
                    default_padding: Size {
                        width: 0,
                        height: 0,
                    },
                    window_border_padding: Size {
                        width: 0,
                        height: 0,
                    },
                },
                item_background_color: Rgb565::BLACK,
                highlight_item_background_color: Rgb565::BLACK,
                highlight_border_color: Rgb565::WHITE,
                highlight_border_width: 1,
                text_color: Rgb565::WHITE,
                corner_radius: 1,
            },
        );
        ui.clear_background().unwrap();

        match (last_down, mouse_down, location) {
            (false, true, loc) => ui.interact(Interaction::Click(loc)),
            (true, true, loc) => ui.interact(Interaction::Drag(loc)),
            (true, false, loc) => ui.interact(Interaction::Release(loc)),
            (false, false, loc) => ui.interact(Interaction::Hover(loc)),
        }

        last_down = mouse_down;

        match page {
            Page::Home => {
                for output in 0..4 {
                    let output = 3 - output;
                    ui.right_panel_ui(32, false, |ui| {
                        ui.style_mut().default_font = ascii::FONT_4X6;

                        ui.add_centered(Label::new(&format!("OUTP {}", output + 1)));
                        ui.add(Spacer::new(Size {
                            width: 0,
                            height: 2,
                        }));
                        ui.add_centered(Label::new("VOLTG"));

                        ui.style_mut().default_font = ascii::FONT_5X8;
                        let precision = if voltages[output].abs() < 10.0 { 2 } else { 1 };
                        if ui
                            .add_centered(
                                Button::new(&format!(
                                    "{:.prec$}",
                                    voltages[output],
                                    prec = precision
                                ))
                                .with_radius(2),
                            )
                            .clicked()
                        {
                            page = Page::EnterNum(Entry::Voltage, output);
                            input_string.clear();
                            orig_string.clear();
                            core::write!(&mut input_string, "{:05.2}", voltages[output]).unwrap();
                            core::write!(&mut orig_string, "{:05.2}", voltages[output]).unwrap();
                        };
                        ui.add(Spacer::new(Size {
                            width: 0,
                            height: 2,
                        }));
                        ui.style_mut().default_font = ascii::FONT_4X6;
                        ui.add_centered(Label::new("CUR LIM"));
                        ui.style_mut().default_font = ascii::FONT_5X8;
                        let precision = if current_limits[output].abs() < 10.0 {
                            2
                        } else {
                            1
                        };

                        if ui
                            .add_centered(
                                Button::new(&format!(
                                    "{:.prec$}",
                                    current_limits[output],
                                    prec = precision
                                ))
                                .with_radius(2),
                            )
                            .clicked()
                        {
                            page = Page::EnterNum(Entry::CurrentLimit, output);
                            input_string.clear();
                            orig_string.clear();
                            core::write!(&mut input_string, "{:05.2}", current_limits[output])
                                .unwrap();
                            core::write!(&mut orig_string, "{:05.2}", current_limits[output])
                                .unwrap();
                        };
                        ui.style_mut().spacing.button_padding.height = 1;
                        ui.add(Spacer::new(Size {
                            width: 0,
                            height: 1,
                        }));
                        ui.style_mut().default_font = ascii::FONT_4X6;
                        if ui
                            .add_centered(Button::new("MSRD V").with_radius(2))
                            .clicked()
                        {
                            page = Page::Chart(Chart::MeasuredVoltage, output)
                        };
                        ui.add(Spacer::new(Size {
                            width: 0,
                            height: 1,
                        }));
                        if ui
                            .add_centered(Button::new("CUR DR").with_radius(2))
                            .clicked()
                        {
                            page = Page::Chart(Chart::CurrentDraw, output)
                        };
                        ui.style_mut().spacing.button_padding.height = 0;

                        Ok(())
                    })
                    .unwrap();
                }
            }
            Page::EnterNum(entry, o) => {
                ui.style_mut().default_font = ascii::FONT_5X8;

                ui.style_mut().spacing.button_padding = Size {
                    width: 12,
                    height: 1,
                };
                ui.add_centered(Label::new(&format!(
                    "Output {} {}: {input_string}",
                    o + 1,
                    match entry {
                        Entry::Voltage => "voltage",
                        Entry::CurrentLimit => "curr lim",
                    }
                )));
                ui.style_mut().default_font = ascii::FONT_6X10;

                let _ = ui.right_panel_ui(32, false, |ui| {
                    ui.add(Spacer::new(Size {
                        width: 0,
                        height: 2,
                    }));

                    if ui
                        .add_centered(IconButton::new(actions::Check).with_radius(2))
                        .clicked()
                    {
                        if let Ok(val) = input_string.parse::<f32>() {
                            match entry {
                                Entry::Voltage => {
                                    voltages[o] = val.max(MIN_VOLTAGE).min(MAX_VOLTAGE)
                                }
                                Entry::CurrentLimit => current_limits[o] = val,
                            }
                            input_string.clear();
                            orig_string.clear();
                            page = Page::Home;
                        }
                    };
                    ui.add(Spacer::new(Size {
                        width: 0,
                        height: 2,
                    }));

                    if ui
                        .add_centered(IconButton::new(actions::Undo).with_radius(2))
                        .clicked()
                    {
                        input_string = orig_string.clone();
                    };
                    ui.add(Spacer::new(Size {
                        width: 0,
                        height: 2,
                    }));

                    if ui
                        .add_centered(IconButton::new(actions::Erase).with_radius(2))
                        .clicked()
                    {
                        input_string.clear();
                    };
                    Ok(())
                });

                let _ = ui.right_panel_ui(32, false, |ui| {
                    if ui.add_centered(Button::new("9").with_radius(2)).clicked() {
                        input_string.push('9');
                    };
                    if ui.add_centered(Button::new("6").with_radius(2)).clicked() {
                        input_string.push('6');
                    };

                    if ui.add_centered(Button::new("3").with_radius(2)).clicked() {
                        input_string.push('3');
                    };
                    if ui.add_centered(Button::new("<").with_radius(2)).clicked() {
                        input_string.pop();
                    };

                    Ok(())
                });

                let _ = ui.right_panel_ui(32, false, |ui| {
                    if ui.add_centered(Button::new("8").with_radius(2)).clicked() {
                        input_string.push('8');
                    };
                    if ui.add_centered(Button::new("5").with_radius(2)).clicked() {
                        input_string.push('5');
                    };

                    if ui.add_centered(Button::new("2").with_radius(2)).clicked() {
                        input_string.push('2');
                    };

                    if ui.add_centered(Button::new(".").with_radius(2)).clicked() {
                        if !input_string.contains('.') {
                            input_string.push('.');
                        }
                    };

                    Ok(())
                });

                let _ = ui.right_panel_ui(32, false, |ui| {
                    if ui.add_centered(Button::new("7").with_radius(2)).clicked() {
                        input_string.push('7');
                    };
                    if ui.add_centered(Button::new("4").with_radius(2)).clicked() {
                        input_string.push('4');
                    };

                    if ui.add_centered(Button::new("1").with_radius(2)).clicked() {
                        input_string.push('1');
                    };

                    if ui.add_centered(Button::new("0").with_radius(2)).clicked() {
                        input_string.push('0');
                    };
                    Ok(())
                });
            }
            Page::Chart(chart, o) => {
                ui.style_mut().default_font = ascii::FONT_5X7;
                ui.add_centered(Label::new(&format!(
                    "Output {} {}",
                    o + 1,
                    match chart {
                        Chart::MeasuredVoltage => "measured voltage",
                        Chart::CurrentDraw => "current draw",
                    }
                )));
                let _ = ui.right_panel_ui(18, false, |ui| {
                    if ui.add_centered(IconButton::new(actions::Check)).clicked() {
                        page = Page::Home;
                        viewport = 0;
                        pan.drag_start = None;
                        pan.x = 0.0;
                        pan.y = 0.0;
                    };
                    if ui.add_centered(IconButton::new(actions::Minus)).clicked() {
                        if viewport != 0 {
                            viewport -= 1
                        };
                    };
                    if ui.add_centered(IconButton::new(actions::Plus)).clicked() {
                        if viewport != 4 {
                            viewport += 1
                        };
                    };
                    if ui
                        .add_centered(IconButton::new(actions::AddCircle))
                        .clicked()
                    {
                        pan.drag_start = None;
                        pan.x = 0.0;
                        pan.y = 0.0;
                    };
                    Ok(())
                });
                let _ = ui.right_panel_ui(110, false, |ui| {
                    let voltages = measured_voltages[o]
                        .iter()
                        .enumerate()
                        .map(|(x, y)| (x as f32, *y))
                        .collect::<Vec<_>>();

                    let currents = current_draws[o]
                        .iter()
                        .enumerate()
                        .map(|(x, y)| (x as f32, *y))
                        .collect::<Vec<_>>();
                    ui.add(match chart {
                        Chart::MeasuredVoltage => Plot::new(voltages.as_slice())
                            .size(110, 56)
                            .border(true)
                            .pan(&mut pan)
                            .range_labels(RangeLabelOptions {
                                font: ascii::FONT_4X6,
                                decimals: 1,
                            })
                            .viewport(viewport_options[viewport])
                            .x_axis(true)
                            .x_ticks(tick_options),
                        Chart::CurrentDraw => Plot::new(currents.as_slice())
                            .size(110, 56)
                            .border(true)
                            .pan(&mut pan)
                            .range_labels(RangeLabelOptions {
                                font: ascii::FONT_4X6,
                                decimals: 1,
                            })
                            .viewport(viewport_options[viewport])
                            .x_axis(true)
                            .x_ticks(tick_options),
                    });
                    Ok(())
                });

            }
        }

        // ui.(|ui| {Ok(())}).unwrap();

        // for output in 0..4 {
        //     ui.add_horizontal(Label::new(&format!("OUTP {}", output + 1)).with_font(ascii::FONT_4X6));
        // }

        window.update(&display);

        let diff = (now.elapsed().as_millis() / 250) as usize - samp_ct;

        for _ in 0..diff {
            for o in 0..3 {
                measured_voltages[o].rotate_left(1);
                current_draws[o].rotate_left(1);
                *measured_voltages[o].last_mut().unwrap() = random_range(-10.0..=10.0) as f32;
                *current_draws[o].last_mut().unwrap() = random_range(-10.0..=10.0) as f32;
            }
        }

        samp_ct += diff;

        for evt in window.events() {
            match evt {
                SimulatorEvent::MouseButtonUp { mouse_btn, point } => {
                    if let MouseButton::Left = mouse_btn {
                        mouse_down = false;
                    }
                    location = point;
                }
                SimulatorEvent::MouseButtonDown { mouse_btn, point } => {
                    if let MouseButton::Left = mouse_btn {
                        mouse_down = true;
                    }
                    location = point;
                }
                SimulatorEvent::MouseMove { point } => {
                    location = point;
                }
                SimulatorEvent::Quit => break 'outer,
                SimulatorEvent::KeyDown {
                    keycode,
                    keymod,
                    repeat,
                } => {
                    for o in 0..3 {
                        measured_voltages[o].rotate_left(1);
                        current_draws[o].rotate_left(1);
                        *measured_voltages[o].last_mut().unwrap() =
                            random_range(-10.0..=10.0) as f32;
                        *current_draws[o].last_mut().unwrap() = random_range(-10.0..=10.0) as f32;
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}
