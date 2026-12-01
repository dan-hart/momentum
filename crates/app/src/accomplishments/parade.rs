// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! The native marching-band overlay and its static reduced-motion frame.

use super::series_color;
use gtk::glib;
use gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

pub(super) struct Parade {
    drawing: gtk::DrawingArea,
    progress: Rc<Cell<Option<f64>>>,
    generation: Rc<Cell<u64>>,
}

impl Parade {
    pub(super) fn new(root: &gtk::Overlay) -> Self {
        let drawing = gtk::DrawingArea::builder()
            .can_target(false)
            .hexpand(true)
            .height_request(170)
            .valign(gtk::Align::Start)
            .margin_top(55)
            .visible(false)
            .build();
        drawing.set_widget_name("accomplishments-parade");
        drawing.set_accessible_role(gtk::AccessibleRole::Presentation);
        let progress = Rc::new(Cell::new(None));
        let frame = progress.clone();
        drawing.set_draw_func(move |_, cr, width, height| {
            draw_parade(cr, f64::from(width), f64::from(height), frame.get());
        });
        root.add_overlay(&drawing);
        root.set_measure_overlay(&drawing, false);
        root.set_clip_overlay(&drawing, true);
        Self {
            drawing,
            progress,
            generation: Rc::new(Cell::new(0)),
        }
    }

    pub(super) fn play(&self) {
        let current = self.generation.get().wrapping_add(1);
        self.generation.set(current);
        self.progress.set(None);
        self.drawing.set_visible(true);
        self.drawing.queue_draw();
        let started = std::time::Instant::now();
        let progress = self.progress.clone();
        let generation = self.generation.clone();
        let animate = gtk::Settings::default().is_some_and(|settings| settings.is_gtk_enable_animations());
        if !animate {
            glib::timeout_add_local_once(
                std::time::Duration::from_millis(1800),
                glib::clone!(
                    #[weak(rename_to = drawing)]
                    self.drawing,
                    move || {
                        if current == generation.get() {
                            drawing.set_visible(false);
                        }
                    }
                ),
            );
            return;
        }
        self.drawing.add_tick_callback(move |drawing, _| {
            if current != generation.get() {
                return glib::ControlFlow::Break;
            }
            let allowed = gtk::Settings::default().is_some_and(|settings| settings.is_gtk_enable_animations());
            let time = started.elapsed().as_secs_f64();
            if time >= 3.1 || drawing.root().is_none() {
                drawing.set_visible(false);
                return glib::ControlFlow::Break;
            }
            progress.set(allowed.then_some(time / 3.1));
            drawing.queue_draw();
            glib::ControlFlow::Continue
        });
    }
}

fn draw_parade(cr: &gtk::cairo::Context, width: f64, height: f64, elapsed: Option<f64>) {
    // The native drawing overlays the workspace without intercepting input or
    // shifting the chart. The orchestra is frozen in formation for Reduce Motion.
    let p = elapsed.unwrap_or(0.5);
    let spacing = (width / 6.4).clamp(30.0, 53.0);
    let first = if elapsed.is_some() {
        -spacing + p * (width + 6.0 * spacing)
    } else {
        width / 2.0 + 2.0 * spacing
    };
    let center = height * 0.52;
    for i in 0..48 {
        let phase = ((i as f64 * 0.221) + p * 1.4) % 1.0;
        let x = (i as f64 * 43.31) % width.max(1.0);
        let y = 10.0 + phase * (height - 20.0);
        let (r, g, b) = series_color(i);
        cr.set_source_rgba(r, g, b, 0.76 * (1.0 - 0.4 * phase));
        cr.save().ok();
        cr.translate(x, y);
        cr.rotate(i as f64 * 1.63 + p * std::f64::consts::TAU);
        cr.rectangle(-2.0, -4.0, 4.0, 8.0);
        cr.fill().ok();
        cr.restore().ok();
    }
    for (index, instrument) in [
        Instrument::Brass,
        Instrument::Drum,
        Instrument::Trombone,
        Instrument::Drum,
        Instrument::Brass,
    ]
    .iter()
    .copied()
    .enumerate()
    {
        let x = first - index as f64 * spacing;
        let step = elapsed.map_or(0.0, |p| (p * 56.0 - index as f64).sin());
        let y = center + step * 7.0;
        let (r, g, b) = series_color(index);
        cr.set_source_rgba(r, g, b, 0.38);
        cr.arc(x, y + spacing * 0.07, spacing * 0.48, 0.0, std::f64::consts::TAU);
        cr.fill().ok();
        cr.save().ok();
        cr.translate(x, y);
        cr.scale(spacing / 48.0, spacing / 48.0);
        draw_musician(cr, (r, g, b), instrument, step);
        cr.restore().ok();
    }
}

#[derive(Clone, Copy)]
enum Instrument {
    Brass,
    Drum,
    Trombone,
}

fn draw_musician(cr: &gtk::cairo::Context, color: (f64, f64, f64), instrument: Instrument, step: f64) {
    let (r, g, b) = color;
    cr.set_source_rgb(0.19, 0.20, 0.26);
    cr.set_line_width(4.0);
    cr.set_line_cap(gtk::cairo::LineCap::Round);
    for side in [-1.0, 1.0] {
        let foot = side * 5.0 + side * step * 6.0;
        cr.move_to(-3.0, 7.0);
        cr.line_to(foot, 17.0);
        cr.line_to(foot + 2.0, 17.0);
    }
    cr.stroke().ok();
    cr.set_source_rgb(r, g, b);
    cr.rectangle(-9.0, -5.0, 12.0, 16.0);
    cr.fill().ok();
    cr.set_source_rgb(1.0, 0.83, 0.57);
    cr.arc(-3.0, -10.0, 5.5, 0.0, std::f64::consts::TAU);
    cr.fill().ok();
    cr.set_source_rgb(r, g, b);
    cr.rectangle(-9.0, -19.0, 12.0, 6.0);
    cr.fill().ok();
    cr.rectangle(-9.5, -14.0, 14.5, 2.0);
    cr.fill().ok();
    cr.set_source_rgb(1.0, 0.74, 0.24);
    match instrument {
        Instrument::Drum => {
            cr.rectangle(0.0, 2.0, 13.0, 9.0);
            cr.fill().ok();
            cr.set_source_rgb(1.0, 0.9, 0.7);
            cr.set_line_width(2.0);
            cr.move_to(1.0, 3.0);
            cr.line_to(12.0, 3.0);
            cr.move_to(1.0, 10.0);
            cr.line_to(12.0, 10.0);
            cr.move_to(3.0, -3.0);
            cr.line_to(7.0, 2.0);
            cr.move_to(12.0, -3.0);
            cr.line_to(9.0, 2.0);
            cr.stroke().ok();
        }
        brass => {
            cr.set_line_width(2.0);
            cr.move_to(1.0, -9.0);
            cr.line_to(15.0, -9.0);
            cr.stroke().ok();
            cr.move_to(11.0, -9.0);
            cr.line_to(18.0, -13.0);
            cr.line_to(18.0, -5.0);
            cr.close_path();
            cr.fill().ok();
            if matches!(brass, Instrument::Trombone) {
                cr.move_to(5.0, -6.0);
                cr.line_to(16.0 + step, -6.0);
                cr.line_to(16.0 + step, -3.0);
                cr.line_to(3.0, -3.0);
                cr.stroke().ok();
            }
        }
    }
}
