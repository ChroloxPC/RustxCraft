//! Animated RC.svg opening splash shared across the launcher and setup GUIs.
use crate::theme::{self, Theme};
use gpui::{
    div, linear_color_stop, linear_gradient, prelude::*, px, rgb, svg, Div, FocusHandle,
    FontWeight, Stateful, Window,
};
use std::time::{Duration, Instant};

pub const HOLD: Duration = Duration::from_millis(1650);
pub const MAX: Duration = Duration::from_millis(2600);
pub const REVEAL: Duration = Duration::from_millis(550);

pub struct OpeningSplash {
    pub started: Option<Instant>,
    pub reveal: Option<Instant>,
    pub focus: FocusHandle,
}

impl OpeningSplash {
    pub fn new(focus: FocusHandle) -> Self {
        Self {
            started: None,
            reveal: None,
            focus,
        }
    }

    pub fn skip(&mut self) {
        self.reveal.get_or_insert_with(Instant::now);
    }

    /// Advances the splash timer. Returns `Some((reveal_fraction, held_secs))` while still
    /// visible, or `None` once finished.
    pub fn advance(&mut self, window: &mut Window, ready: bool) -> Option<(f32, f32)> {
        if crate::sky::motion() == crate::sky::Motion::Still {
            return None;
        }
        let held = self.started.get_or_insert_with(Instant::now).elapsed();
        if self.reveal.is_none() && ((held >= HOLD && ready) || held >= MAX) {
            self.reveal = Some(Instant::now());
        }
        let reveal = self.reveal.map_or(0., |at| {
            (at.elapsed().as_secs_f32() / REVEAL.as_secs_f32()).min(1.)
        });
        if reveal >= 1. {
            return None;
        }
        window.request_animation_frame();
        Some((reveal, held.as_secs_f32()))
    }
}

pub fn ease_out_cubic(x: f32) -> f32 {
    rustxcraft_theme::ease_out_cubic(x)
}

/// Builds the full-window animated RC.svg opening overlay.
pub fn overlay(splash: &OpeningSplash, held: f32, reveal: f32, t: &Theme) -> Stateful<Div> {
    let enter = ease_out_cubic((held / 0.45).clamp(0., 1.));
    let fade = 1. - ease_out_cubic(reveal);
    let progress = if splash.reveal.is_some() {
        1.0
    } else {
        (held / HOLD.as_secs_f32()).clamp(0.05, 0.96)
    };
    let pulse = 0.72 + 0.28 * (held * 4.2).sin().abs();
    let shimmer = ((held * 0.85).fract() * 140. - 20.).clamp(0., 100.);

    // Subtle festive snow sparkles drifting over the RC emblem stage.
    let sparkles = (0..18).map(|i| {
        let fi = i as f32;
        let x_pct = ((fi * 17.3 + 7.) % 92.) + 4.;
        let y_pct = ((fi * 23.7 + held * (14. + (i % 4) as f32 * 5.)) % 92.) + 4.;
        let sz = if i % 3 == 0 { 4. } else { 2.5 };
        let color = if i % 4 == 0 {
            rgb(0xffb066)
        } else {
            rgb(0xffffff)
        };
        div()
            .absolute()
            .left(gpui::relative(x_pct / 100.))
            .top(gpui::relative(y_pct / 100.))
            .size(px(sz))
            .rounded_full()
            .bg(color.opacity(0.45 * fade * (0.5 + 0.5 * (held * 3. + fi).sin().abs())))
    });

    let artwork = div()
        .relative()
        .w(px(520.))
        .max_w(gpui::relative(0.82))
        .h(px(292.))
        .rounded(px(22.))
        .overflow_hidden()
        .border_1()
        .border_color(rgb(0xff9248).opacity(0.45 * pulse * fade))
        .bg(rgb(0x09090c))
        .shadow(vec![gpui::BoxShadow {
            color: rgb(0xff6a13).opacity(0.32 * pulse * fade).into(),
            offset: gpui::point(px(0.), px(10.)),
            blur_radius: px(42.),
            spread_radius: px(2.),
            inset: false,
        }])
        .child(
            svg()
                .path("opening/RC.svg")
                .size_full()
                .opacity(enter * fade),
        )
        // Diagonal metallic shine sweep across the RC crest
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(gpui::relative(shimmer / 100.))
                .w(px(72.))
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(gpui::transparent_black(), 0.),
                    linear_color_stop(gpui::white().opacity(0.11 * fade), 0.5),
                )),
        )
        .when(reveal == 0., |d| d.top(px(16. * (1. - enter))))
        .when(reveal > 0., |d| d.top(px(-22. * ease_out_cubic(reveal))));

    let footer = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .mt(px(18.))
        .opacity(enter * fade)
        .child(
            div()
                .font_family(theme::DISPLAY_FONT)
                .font_weight(FontWeight::BOLD)
                .text_size(px(22.))
                .text_color(t.ink)
                .child("RUSTXCRAFT"),
        )
        .child(
            div()
                .text_size(px(12.5))
                .text_color(rgb(0xffcf8b))
                .child("Christmas Winter Edition · Offline & Cracked Ready"),
        )
        .child(
            div()
                .w(px(280.))
                .h(px(5.))
                .rounded_full()
                .overflow_hidden()
                .bg(gpui::white().opacity(0.12))
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(progress))
                        .rounded_full()
                        .bg(linear_gradient(
                            90.,
                            linear_color_stop(rgb(0xc22030), 0.),
                            linear_color_stop(rgb(0xffa447), 1.),
                        )),
                ),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(gpui::white().opacity(0.45))
                .child("Click or press any key to skip"),
        );

    div()
        .id("opening")
        .track_focus(&splash.focus)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .bg(t.page.opacity(fade))
        .when(reveal == 0., |d| d.cursor_pointer())
        .children(sparkles)
        .child(artwork)
        .child(footer)
}

#[cfg(test)]
mod tests {
    #[test]
    fn embedded_rc_svg_is_valid_xml_payload() {
        let text = std::str::from_utf8(crate::blocks::RC_OPENING_SVG).unwrap();
        assert!(text.starts_with("<svg"));
        assert!(text.trim_end().ends_with("</svg>"));
        assert!(text.contains("RustxCraft Launcher"));
        assert!(!text.contains("<c2pa:manifest"));
    }
}
