//! Sizes and distances between widgets.

use crate::{
    Grid, Margin,
    emath::{Rect, Vec2, pos2, vec2},
    widgets::{DragValue, Widget, reset_button},
};

use super::ScrollStyle;

/// Controls the sizes and distances between widgets.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Spacing {
    /// Horizontal and vertical spacing between widgets.
    ///
    /// To add extra space between widgets, use [`crate::Ui::add_space`].
    ///
    /// `item_spacing` is inserted _after_ adding a widget, so to increase the spacing between
    /// widgets `A` and `B` you need to change `item_spacing` before adding `A`.
    pub item_spacing: Vec2,

    /// Horizontal and vertical margins within a window frame.
    pub window_margin: Margin,

    /// Button size is text size plus this on each side
    pub button_padding: Vec2,

    /// Horizontal and vertical margins within a menu frame.
    pub menu_margin: Margin,

    /// Indent collapsing regions etc by this much.
    pub indent: f32,

    /// Minimum size of a [`DragValue`], color picker button, and other small widgets.
    /// `interact_size.y` is the default height of button, slider, etc.
    /// Anything clickable should be (at least) this size.
    pub interact_size: Vec2, // TODO(emilk): rename min_interact_size ?

    /// Default width of a [`crate::Slider`].
    pub slider_width: f32,

    /// Default rail height of a [`crate::Slider`].
    pub slider_rail_height: f32,

    /// Default (minimum) width of a [`crate::ComboBox`].
    pub combo_width: f32,

    /// Default width of a [`crate::TextEdit`].
    pub text_edit_width: f32,

    /// Additional vertical spacing between lines of text.
    pub extra_text_line_spacing: f32,

    /// Checkboxes, radio button and collapsing headers have an icon at the start.
    /// This is the width/height of the outer part of this icon (e.g. the BOX of the checkbox).
    pub icon_width: f32,

    /// Checkboxes, radio button and collapsing headers have an icon at the start.
    /// This is the width/height of the inner part of this icon (e.g. the check of the checkbox).
    pub icon_width_inner: f32,

    /// Checkboxes, radio button and collapsing headers have an icon at the start.
    /// This is the spacing between the icon and the text
    pub icon_spacing: f32,

    /// The size used for the [`crate::Ui::max_rect`] the first frame.
    ///
    /// Text will wrap at this width, and images that expand to fill the available space
    /// will expand to this size.
    ///
    /// If the contents are smaller than this size, the area will shrink to fit the contents.
    /// If the contents overflow, the area will grow.
    pub default_area_size: Vec2,

    /// Width of a tooltip (`on_hover_ui`, `on_hover_text` etc).
    pub tooltip_width: f32,

    /// The default wrapping width of a menu.
    ///
    /// Items longer than this will wrap to a new line.
    pub menu_width: f32,

    /// Horizontal distance between a menu and a submenu.
    pub menu_spacing: f32,

    /// End indented regions with a horizontal line
    pub indent_ends_with_horizontal_line: bool,

    /// Height of a combo-box before showing scroll bars.
    pub combo_height: f32,

    /// Controls the spacing of a [`crate::ScrollArea`].
    pub scroll: ScrollStyle,
}

impl Spacing {
    /// Returns small icon rectangle and big icon rectangle.
    ///
    /// Anchors at the physical left edge of `rect`; see
    /// [`Self::icon_rectangles_reading_start`] for the direction-aware variant.
    pub fn icon_rectangles(&self, rect: Rect) -> (Rect, Rect) {
        let icon_width = self.icon_width;
        let big_icon_rect = Rect::from_center_size(
            pos2(rect.left() + icon_width * 0.5, rect.center().y),
            vec2(icon_width, icon_width),
        );

        let small_icon_rect =
            Rect::from_center_size(big_icon_rect.center(), Vec2::splat(self.icon_width_inner));

        (small_icon_rect, big_icon_rect)
    }

    /// [`Self::icon_rectangles`] anchored at the reading-start edge of `rect`:
    /// identical in left-to-right interfaces; mirrored to `rect.right() - icon_width/2`
    /// when `rtl` is set. Prefer this over [`Self::icon_rectangles`], whose anchor is
    /// the physical left edge.
    pub fn icon_rectangles_reading_start(&self, rect: Rect, rtl: bool) -> (Rect, Rect) {
        let icon_width = self.icon_width;
        let anchor_x = if rtl {
            rect.right() - icon_width * 0.5
        } else {
            rect.left() + icon_width * 0.5
        };
        let big_icon_rect = Rect::from_center_size(
            pos2(anchor_x, rect.center().y),
            vec2(icon_width, icon_width),
        );

        let small_icon_rect =
            Rect::from_center_size(big_icon_rect.center(), Vec2::splat(self.icon_width_inner));

        (small_icon_rect, big_icon_rect)
    }
}

impl Default for Spacing {
    fn default() -> Self {
        Self {
            item_spacing: vec2(8.0, 4.0),
            window_margin: Margin::same(6),
            menu_margin: Margin::same(6),
            button_padding: vec2(8.0, 2.0),
            indent: 18.0, // match checkbox/radio-button with `button_padding.x + icon_width + icon_spacing`
            interact_size: vec2(40.0, 20.0),
            slider_width: 100.0,
            slider_rail_height: 8.0,
            combo_width: 100.0,
            text_edit_width: 280.0,
            extra_text_line_spacing: 0.0,
            icon_width: 14.0,
            icon_width_inner: 8.0,
            icon_spacing: 4.0,
            default_area_size: vec2(600.0, 400.0),
            tooltip_width: 500.0,
            menu_width: 400.0,
            menu_spacing: 2.0,
            combo_height: 200.0,
            scroll: Default::default(),
            indent_ends_with_horizontal_line: false,
        }
    }
}

impl Spacing {
    pub fn ui(&mut self, ui: &mut crate::Ui) {
        let Self {
            item_spacing,
            window_margin,
            menu_margin,
            button_padding,
            indent,
            interact_size,
            slider_width,
            slider_rail_height,
            combo_width,
            text_edit_width,
            extra_text_line_spacing,
            icon_width,
            icon_width_inner,
            icon_spacing,
            default_area_size,
            tooltip_width,
            menu_width,
            menu_spacing,
            indent_ends_with_horizontal_line,
            combo_height,
            scroll,
        } = self;

        Grid::new("spacing").num_columns(2).show(ui, |ui| {
            ui.label("Item spacing");
            ui.add(two_drag_values(item_spacing, 0.0..=20.0));
            ui.end_row();

            ui.label("Window margin");
            ui.add(window_margin);
            ui.end_row();

            ui.label("ScrollArea margin");
            scroll.content_margin.ui(ui);
            ui.end_row();

            ui.label("Menu margin");
            ui.add(menu_margin);
            ui.end_row();

            ui.label("Button padding");
            ui.add(two_drag_values(button_padding, 0.0..=20.0));
            ui.end_row();

            ui.label("Interact size")
                .on_hover_text("Minimum size of an interactive widget");
            ui.add(two_drag_values(interact_size, 4.0..=60.0));
            ui.end_row();

            ui.label("Indent");
            ui.add(DragValue::new(indent).range(0.0..=100.0));
            ui.end_row();

            ui.label("Slider width");
            ui.add(DragValue::new(slider_width).range(0.0..=1000.0));
            ui.end_row();

            ui.label("Slider rail height");
            ui.add(DragValue::new(slider_rail_height).range(0.0..=50.0));
            ui.end_row();

            ui.label("ComboBox width");
            ui.add(DragValue::new(combo_width).range(0.0..=1000.0));
            ui.end_row();

            ui.label("Default area size");
            ui.add(two_drag_values(default_area_size, 0.0..=1000.0));
            ui.end_row();

            ui.label("TextEdit width");
            ui.add(DragValue::new(text_edit_width).range(0.0..=1000.0));
            ui.end_row();

            ui.label("Extra text line spacing");
            ui.add(DragValue::new(extra_text_line_spacing).range(0.0..=20.0));
            ui.end_row();

            ui.label("Tooltip wrap width");
            ui.add(DragValue::new(tooltip_width).range(0.0..=1000.0));
            ui.end_row();

            ui.label("Default menu width");
            ui.add(DragValue::new(menu_width).range(0.0..=1000.0));
            ui.end_row();

            ui.label("Menu spacing")
                .on_hover_text("Horizontal spacing between menus");
            ui.add(DragValue::new(menu_spacing).range(0.0..=10.0));
            ui.end_row();

            ui.label("Checkboxes etc");
            ui.vertical(|ui| {
                ui.add(
                    DragValue::new(icon_width)
                        .prefix("outer icon width:")
                        .range(0.0..=60.0),
                );
                ui.add(
                    DragValue::new(icon_width_inner)
                        .prefix("inner icon width:")
                        .range(0.0..=60.0),
                );
                ui.add(
                    DragValue::new(icon_spacing)
                        .prefix("spacing:")
                        .range(0.0..=10.0),
                );
            });
            ui.end_row();
        });

        ui.checkbox(
            indent_ends_with_horizontal_line,
            "End indented regions with a horizontal separator",
        );

        ui.horizontal(|ui| {
            ui.label("Max height of a combo box");
            ui.add(DragValue::new(combo_height).range(0.0..=1000.0));
        });

        ui.collapsing("Scroll Area", |ui| {
            scroll.ui(ui);
        });

        ui.vertical_centered(|ui| reset_button(ui, self, "Reset spacing"));
    }
}

// TODO(emilk): improve and standardize
fn two_drag_values(value: &mut Vec2, range: core::ops::RangeInclusive<f32>) -> impl Widget + '_ {
    move |ui: &mut crate::Ui| {
        ui.horizontal(|ui| {
            ui.add(
                DragValue::new(&mut value.x)
                    .range(range.clone())
                    .prefix("x: "),
            );
            ui.add(
                DragValue::new(&mut value.y)
                    .range(range.clone())
                    .prefix("y: "),
            );
        })
        .response
    }
}

#[cfg(test)]
mod tests {
    use emath::{Pos2, Rect, Vec2, pos2};

    use super::Spacing;

    /// A helper cell rect and the spacing the icon helpers read their sizes from.
    fn fixture() -> (Rect, Spacing) {
        let rect = Rect::from_min_size(pos2(100.0, 50.0), Vec2::splat(40.0));
        (rect, Spacing::default())
    }

    /// The reading-start variant is identical to `icon_rectangles` in a
    /// left-to-right interface.
    #[test]
    fn icon_rectangles_reading_start_matches_ltr_anchor() {
        let (rect, spacing) = fixture();
        assert_eq!(
            spacing.icon_rectangles_reading_start(rect, false),
            spacing.icon_rectangles(rect),
            "the reading-start anchor is the physical left edge in a left-to-right \
             interface"
        );
    }

    /// Under a right-to-left interface the anchor mirrors to the right edge; the
    /// icon keeps its size and vertical position.
    #[test]
    fn icon_rectangles_reading_start_mirrors_in_rtl() {
        let (rect, spacing) = fixture();
        let (small, big) = spacing.icon_rectangles_reading_start(rect, true);
        assert!(
            (big.center().x - (rect.right() - spacing.icon_width * 0.5)).abs() < 1e-5,
            "the big icon center should sit at right - icon_width/2, got {:?}",
            big.center()
        );
        assert_eq!(big.size(), Vec2::splat(spacing.icon_width));
        assert!((big.center().y - rect.center().y).abs() < 1e-5);
        assert_eq!(
            small.center(),
            big.center(),
            "the small icon stays concentric"
        );
    }

    /// The small icon is concentric with the big icon in both directions.
    #[test]
    fn icon_rectangles_small_icon_is_concentric() {
        let (rect, spacing) = fixture();
        for rtl in [false, true] {
            let (small, big) = spacing.icon_rectangles_reading_start(rect, rtl);
            assert_eq!(small.center(), big.center(), "rtl = {rtl}");
            assert_eq!(small.size(), Vec2::splat(spacing.icon_width_inner));
        }
        let (_, big_ltr) = spacing.icon_rectangles(rect);
        assert_eq!(big_ltr.center(), Pos2::new(100.0 + 7.0, 70.0));
    }
}
