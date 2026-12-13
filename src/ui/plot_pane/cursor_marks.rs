//! The marks that show the cursors on a plot (spec 027): their lines, a tab naming each X cursor
//! on the top edge, the name and level of each Y cursor, and the ΔY mark between two Y cursors.
//!
//! The marks are painted over the plot rather than added to it as items, so that they neither
//! enter the legend nor change its automatic bounds. The design is our own; the RSpice simulator
//! was only a source of ideas for it.
//!
//! Where each mark goes is worked out by pure functions over rectangles, which the tests check;
//! [`paint_cursor_marks`] only paints what they place.

use eframe::egui::emath::GuiRounding as _;
use eframe::egui::{
    Align2, CursorIcon, FontId, Id, Rect, Sense, Stroke, Ui, Vec2, WidgetInfo, accesskit::Role,
    pos2, vec2,
};
use egui_plot::PlotTransform;

use super::palette::CursorColors;

/// The height of a tab, in points.
const TAB_HEIGHT: f32 = 13.0;
/// The room beside the name inside a tab.
const TAB_PADDING: f32 = 3.0;
/// The least width of a tab.
const TAB_MIN_WIDTH: f32 = 14.0;
/// The room between two tabs side by side at an edge.
const TAB_SPACING: f32 = 2.0;
/// The size of the names on tabs and of the Y labels.
const MARK_FONT_SIZE: f32 = 9.0;
/// How far a Y label keeps from its line.
const LABEL_GAP: f32 = 3.0;
/// Where the Y labels start, from the left edge of the plot.
const LABEL_INSET: f32 = 4.0;
/// The room between two Y labels side by side.
const LABEL_SPACING: f32 = 6.0;
/// Where the ΔY mark stands, from the right edge of the plot.
const DELTA_INSET: f32 = 10.0;
/// How far the end ticks of the ΔY mark reach to each side.
const DELTA_TICK: f32 = 3.0;
/// The room between the ΔY mark and its text.
const DELTA_TEXT_GAP: f32 = 5.0;

/// A horizontal cursor to mark: where it is and what its label says.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct YMark {
    /// The level in plot coordinates.
    pub level: f64,
    /// The text beside the line, such as `Y1 2.5 V`.
    pub label: String,
}

/// Everything about the cursors of one plot that its marks show.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct CursorMarks {
    /// X1 and X2 in plot coordinates; on a logarithmic axis, the powers of ten.
    pub x: [Option<f64>; 2],
    /// Y1 and Y2 of this plot.
    pub y: [Option<YMark>; 2],
    /// The text of the ΔY mark, when both Y cursors belong to this plot.
    pub delta_y: Option<String>,
    /// Whether this plot names the X cursors: the only plot, or the topmost of a stack.
    pub x_tabs: bool,
    /// The colors of the cursors.
    pub colors: CursorColors,
}

/// How opaque the veil behind a cursor label is.
const BACKDROP_ALPHA: f32 = 0.7;
/// Room in points that the veil takes around a label.
const LABEL_PAD: f32 = 2.0;

/// The side of the view that a cursor outside it lies beyond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edge {
    /// Before the visible range.
    Left,
    /// After the visible range.
    Right,
}

/// Where a tab naming an X cursor goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TabPlacement {
    /// On the top edge, centered on the cursor's line.
    OnLine {
        /// 0 for X1, 1 for X2.
        index: usize,
        /// The rectangle of the tab.
        rect: Rect,
    },
    /// In a top corner, for a cursor outside the view (spec 027, FR-009).
    OffView {
        /// 0 for X1, 1 for X2.
        index: usize,
        /// The side the cursor lies beyond.
        edge: Edge,
        /// The rectangle of the tab.
        rect: Rect,
    },
}

/// The width of a tab holding a name `text_width` wide.
fn tab_width(text_width: f32) -> f32 {
    (text_width + 2.0 * TAB_PADDING).max(TAB_MIN_WIDTH)
}

/// Places the tabs of the X cursors, each `widths` wide. A cursor whose line is at `lines`
/// (screen X, inside `frame`) gets a tab centered on its line at the top of the plot, moved inward
/// where it would cross a side; when the tabs of X1 and X2 would overlap, X2's goes one tab lower,
/// still on its own line. A cursor outside the view, beyond the edge in `off`, gets a tab in that
/// top corner; two in one corner sit side by side, X1 nearer the edge.
pub(super) fn tab_layout(
    frame: Rect,
    lines: [Option<f32>; 2],
    off: [Option<Edge>; 2],
    widths: [f32; 2],
) -> Vec<TabPlacement> {
    let mut placed: Vec<TabPlacement> = Vec::new();
    for (index, line) in lines.into_iter().enumerate() {
        let Some(x) = line else { continue };
        let width = widths[index];
        let left = (x - width / 2.0).clamp(frame.left(), (frame.right() - width).max(frame.left()));
        let mut rect = Rect::from_min_size(pos2(left, frame.top()), vec2(width, TAB_HEIGHT));
        let crowded = placed.iter().any(|tab| {
            matches!(tab, TabPlacement::OnLine { rect: other, .. }
                if other.x_range().intersects(rect.x_range()) && other.top() == rect.top())
        });
        if crowded {
            rect = rect.translate(vec2(0.0, TAB_HEIGHT + 1.0));
        }
        placed.push(TabPlacement::OnLine { index, rect });
    }
    let (mut from_left, mut from_right) = (frame.left(), frame.right());
    for (index, edge) in off.into_iter().enumerate() {
        let Some(edge) = edge else { continue };
        let width = widths[index];
        let left = match edge {
            Edge::Left => {
                let left = from_left;
                from_left += width + TAB_SPACING;
                left
            }
            Edge::Right => {
                from_right -= width;
                let left = from_right;
                from_right -= TAB_SPACING;
                left
            }
        };
        let rect = Rect::from_min_size(pos2(left, frame.top()), vec2(width, TAB_HEIGHT));
        placed.push(TabPlacement::OffView { index, edge, rect });
    }
    placed
}

/// The X range as wide as `range` and centered on `x`.
pub(super) fn centered_window(x: f64, (lo, hi): (f64, f64)) -> (f64, f64) {
    let half = (hi - lo) / 2.0;
    (x - half, x + half)
}

/// The text of the tab of a cursor outside the view: its name with an arrow toward it, as the
/// guillemet `‹` or `›` when the font has `arrows`, otherwise `<` or `>`.
pub(super) fn off_view_name(index: usize, edge: Edge, arrows: bool) -> String {
    let name = format!("X{}", index + 1);
    match (edge, arrows) {
        (Edge::Left, true) => format!("\u{2039}{name}"),
        (Edge::Left, false) => format!("<{name}"),
        (Edge::Right, true) => format!("{name}\u{203a}"),
        (Edge::Right, false) => format!("{name}>"),
    }
}

/// The top of a Y label `height` high for a line at `line`: above the line, or below it where
/// the top of the plot would cut it.
pub(super) fn y_label_top(line: f32, height: f32, frame: Rect) -> f32 {
    let above = line - LABEL_GAP - height;
    if above >= frame.top() {
        above
    } else {
        line + LABEL_GAP
    }
}

/// The rectangles of the Y labels, each of its size, for lines at the given screen Y. They start
/// at the left edge; when the two would overlap, Y2's moves right past Y1's.
pub(super) fn y_label_rects(frame: Rect, lines: [Option<(f32, Vec2)>; 2]) -> [Option<Rect>; 2] {
    let place = |(line, size): (f32, Vec2)| {
        Rect::from_min_size(
            pos2(frame.left() + LABEL_INSET, y_label_top(line, size.y, frame)),
            size,
        )
    };
    let first = lines[0].map(place);
    let mut second = lines[1].map(place);
    if let (Some(a), Some(b)) = (first, second)
        && a.intersects(b)
    {
        second = Some(b.translate(vec2(a.width() + LABEL_SPACING, 0.0)));
    }
    [first, second]
}

/// Paints the marks of the cursors of one plot, and returns the X range to show when the user
/// asked to bring a cursor into view.
pub(super) fn paint_cursor_marks(
    ui: &Ui,
    transform: &PlotTransform,
    marks: &CursorMarks,
    id: Id,
) -> Option<(f64, f64)> {
    let frame = *transform.frame();
    let painter = ui.painter().with_clip_rect(frame);
    let font = FontId::monospace(MARK_FONT_SIZE);
    // Where the cursors inside the plot are on screen.
    let line_x = marks.x.map(|x| {
        x.filter(|x| x.is_finite())
            .map(|x| transform.position_from_point_x(x))
            .filter(|at| frame.x_range().contains(*at))
    });
    let line_y = [0, 1].map(|i| {
        marks.y[i]
            .as_ref()
            .filter(|y| y.level.is_finite())
            .map(|y| transform.position_from_point_y(y.level))
            .filter(|at| frame.y_range().contains(*at))
    });

    // One device pixel, on the pixel grid: crisp at any scale (FR-004).
    let pixels_per_point = ui.ctx().pixels_per_point();
    let hairline = 1.0 / pixels_per_point;
    for (i, at) in line_x.iter().enumerate() {
        if let Some(at) = at {
            painter.vline(
                at.round_to_pixel_center(pixels_per_point),
                frame.y_range(),
                Stroke::new(hairline, marks.colors.of(i)),
            );
        }
    }
    for (i, at) in line_y.iter().enumerate() {
        if let Some(at) = at {
            painter.hline(
                frame.x_range(),
                at.round_to_pixel_center(pixels_per_point),
                Stroke::new(hairline, marks.colors.of(i)),
            );
        }
    }

    // The tabs naming the X cursors, in the plot's own color on the cursor's (FR-005), and those
    // of the cursors outside the view, which bring them back (FR-009, FR-010).
    let mut window = None;
    if marks.x_tabs {
        let bounds = transform.bounds();
        let (lo, hi) = (bounds.min()[0], bounds.max()[0]);
        let off = marks.x.map(|x| match x {
            Some(x) if x.is_finite() && x < lo => Some(Edge::Left),
            Some(x) if x.is_finite() && x > hi => Some(Edge::Right),
            _ => None,
        });
        let arrows = ui
            .ctx()
            .fonts_mut(|f| f.has_glyph(&font, '\u{2039}') && f.has_glyph(&font, '\u{203a}'));
        let background = ui.visuals().extreme_bg_color;
        let names = [0, 1].map(|i| {
            let text = off[i].map_or_else(
                || format!("X{}", i + 1),
                |edge| off_view_name(i, edge, arrows),
            );
            painter.layout_no_wrap(text, font.clone(), background)
        });
        let widths = [0, 1].map(|i| tab_width(names[i].size().x));
        for tab in tab_layout(frame, line_x, off, widths) {
            let (index, rect) = match tab {
                TabPlacement::OnLine { index, rect } => (index, rect),
                TabPlacement::OffView { index, edge, rect } => {
                    if let Some(x) = marks.x[index]
                        && off_view_tab(ui, rect, id.with(("cursor-off-view", index)), index, edge)
                    {
                        window = Some(centered_window(x, (lo, hi)));
                    }
                    (index, rect)
                }
            };
            painter.rect_filled(rect, 1.0, marks.colors.of(index));
            let name = &names[index];
            painter.galley(rect.center() - name.size() / 2.0, name.clone(), background);
        }
    }

    // A dark veil behind the labels, so that they read over traces and over each other.
    let backdrop = ui.visuals().extreme_bg_color.gamma_multiply(BACKDROP_ALPHA);
    // The names and levels of the Y cursors, in their colors (FR-006).
    let labels = [0, 1].map(|i| {
        marks.y[i]
            .as_ref()
            .map(|y| painter.layout_no_wrap(y.label.clone(), font.clone(), marks.colors.of(i)))
    });
    let sizes = [0, 1].map(|i| {
        line_y[i]
            .zip(labels[i].as_ref())
            .map(|(at, galley)| (at, galley.size()))
    });
    for (i, rect) in y_label_rects(frame, sizes).into_iter().enumerate() {
        if let (Some(rect), Some(galley)) = (rect, &labels[i]) {
            painter.rect_filled(rect.expand(LABEL_PAD), 2.0, backdrop);
            painter.galley(rect.min, galley.clone(), marks.colors.of(i));
        }
    }

    // The ΔY mark between the two Y cursors (FR-007).
    if let (Some(text), [Some(a), Some(b)]) = (&marks.delta_y, &marks.y)
        && a.level.is_finite()
        && b.level.is_finite()
    {
        let clamp = |level: f64| {
            transform
                .position_from_point_y(level)
                .clamp(frame.top(), frame.bottom())
        };
        let (a, b) = (clamp(a.level), clamp(b.level));
        let (top, bottom) = (a.min(b), a.max(b));
        let x = frame.right() - DELTA_INSET;
        let color = ui.visuals().strong_text_color();
        let stroke = Stroke::new(1.0, color);
        painter.vline(x, top..=bottom, stroke);
        for y in [top, bottom] {
            painter.hline(x - DELTA_TICK..=x + DELTA_TICK, y, stroke);
        }
        let galley = painter.layout_no_wrap(text.clone(), font, color);
        let rect = Align2::RIGHT_CENTER.anchor_size(
            pos2(x - DELTA_TEXT_GAP, (top + bottom) / 2.0),
            galley.size(),
        );
        painter.rect_filled(rect.expand(LABEL_PAD), 2.0, backdrop);
        painter.galley(rect.min, galley, color);
    }
    window
}

/// The button that the tab of a cursor outside the view is: a hand over it, a tip, and whether
/// it was clicked.
fn off_view_tab(ui: &Ui, rect: Rect, id: Id, index: usize, edge: Edge) -> bool {
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            ui.is_enabled(),
            format!("Bring X{} into view", index + 1),
        )
    });
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let side = match edge {
        Edge::Left => "before",
        Edge::Right => "after",
    };
    response
        .on_hover_text(format!(
            "X{} is {side} the view: click to center on it",
            index + 1
        ))
        .clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Rect {
        Rect::from_min_max(pos2(100.0, 50.0), pos2(700.0, 450.0))
    }

    fn on_line(tabs: &[TabPlacement], wanted: usize) -> Rect {
        tabs.iter()
            .find_map(|tab| match tab {
                TabPlacement::OnLine { index, rect } if *index == wanted => Some(*rect),
                _ => None,
            })
            .expect("placed")
    }

    fn off_view(tabs: &[TabPlacement], wanted: usize) -> (Edge, Rect) {
        tabs.iter()
            .find_map(|tab| match tab {
                TabPlacement::OffView { index, edge, rect } if *index == wanted => {
                    Some((*edge, *rect))
                }
                _ => None,
            })
            .expect("placed")
    }

    #[test]
    fn a_tab_sits_on_the_top_edge_centered_on_its_line() {
        let tabs = tab_layout(frame(), [Some(300.0), None], [None; 2], [20.0, 20.0]);
        assert_eq!(tabs.len(), 1);
        let tab = on_line(&tabs, 0);
        assert_eq!(tab.top(), 50.0);
        assert_eq!(tab.center().x, 300.0);
        assert_eq!(tab.size(), vec2(20.0, 13.0));
    }

    #[test]
    fn a_tab_is_as_wide_as_its_name_and_never_narrow() {
        assert_eq!(tab_width(14.0), 20.0);
        assert_eq!(tab_width(4.0), 14.0);
    }

    #[test]
    fn a_tab_at_a_side_stays_inside_the_plot() {
        let tabs = tab_layout(frame(), [Some(101.0), Some(699.0)], [None; 2], [20.0, 20.0]);
        assert_eq!(on_line(&tabs, 0).left(), 100.0);
        assert_eq!(on_line(&tabs, 1).right(), 700.0);
    }

    #[test]
    fn close_tabs_are_set_one_above_the_other_on_their_own_lines() {
        let tabs = tab_layout(frame(), [Some(300.0), Some(305.0)], [None; 2], [20.0, 20.0]);
        let (one, two) = (on_line(&tabs, 0), on_line(&tabs, 1));
        assert!(!one.intersects(two), "{one:?} {two:?}");
        assert_eq!(two.top(), one.top() + 14.0);
        assert_eq!(one.center().x, 300.0);
        assert_eq!(two.center().x, 305.0);
        // Apart, they share the top edge.
        let tabs = tab_layout(frame(), [Some(300.0), Some(400.0)], [None; 2], [20.0, 20.0]);
        assert_eq!(on_line(&tabs, 1).top(), 50.0);
    }

    #[test]
    fn a_y_label_sits_above_its_line_or_below_it_at_the_top() {
        assert_eq!(y_label_top(200.0, 10.0, frame()), 187.0);
        assert_eq!(y_label_top(55.0, 10.0, frame()), 58.0);
    }

    #[test]
    fn overlapping_y_labels_are_set_side_by_side() {
        let size = vec2(60.0, 10.0);
        let [one, two] = y_label_rects(frame(), [Some((200.0, size)), Some((204.0, size))]);
        let (one, two) = (one.expect("Y1"), two.expect("Y2"));
        assert_eq!(one.left(), 104.0);
        assert_eq!(two.left(), 104.0 + 60.0 + 6.0);
        let [_, apart] = y_label_rects(frame(), [Some((200.0, size)), Some((300.0, size))]);
        assert_eq!(apart.expect("Y2").left(), 104.0);
    }

    #[test]
    fn tabs_of_cursors_outside_the_view_sit_in_the_corners() {
        let tabs = tab_layout(
            frame(),
            [None; 2],
            [Some(Edge::Left), Some(Edge::Right)],
            [24.0, 24.0],
        );
        let (edge, one) = off_view(&tabs, 0);
        assert_eq!(edge, Edge::Left);
        assert_eq!(one.min, pos2(100.0, 50.0));
        let (edge, two) = off_view(&tabs, 1);
        assert_eq!(edge, Edge::Right);
        assert_eq!(two.right(), 700.0);
        assert_eq!(two.top(), 50.0);
    }

    #[test]
    fn two_tabs_in_one_corner_sit_side_by_side_x1_nearer_the_edge() {
        let both = [Some(Edge::Left); 2];
        let tabs = tab_layout(frame(), [None; 2], both, [24.0, 24.0]);
        let (one, two) = (off_view(&tabs, 0).1, off_view(&tabs, 1).1);
        assert_eq!(one.left(), 100.0);
        assert_eq!(two.left(), 126.0);
        let both = [Some(Edge::Right); 2];
        let tabs = tab_layout(frame(), [None; 2], both, [24.0, 24.0]);
        let (one, two) = (off_view(&tabs, 0).1, off_view(&tabs, 1).1);
        assert_eq!(one.right(), 700.0);
        assert_eq!(two.right(), 674.0);
    }

    #[test]
    fn the_window_keeps_its_width_and_centers_on_the_cursor() {
        assert_eq!(centered_window(10.0, (0.0, 4.0)), (8.0, 12.0));
        assert_eq!(centered_window(-1.0, (2.0, 3.0)), (-1.5, -0.5));
    }

    #[test]
    fn an_off_view_name_points_toward_its_cursor() {
        assert_eq!(off_view_name(0, Edge::Left, true), "\u{2039}X1");
        assert_eq!(off_view_name(1, Edge::Right, true), "X2\u{203a}");
        assert_eq!(off_view_name(0, Edge::Left, false), "<X1");
        assert_eq!(off_view_name(1, Edge::Right, false), "X2>");
    }

    /// The fixed-width font of the application has the guillemets, so the arrows are drawn as
    /// such rather than with the fallback.
    #[test]
    fn the_monospace_font_has_the_arrows() {
        let ctx = eframe::egui::Context::default();
        ctx.set_fonts(crate::ui::theme::font_definitions());
        // The fonts are loaded by the first frame; no renderer takes the textures.
        let mut output = ctx.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
        let font = FontId::monospace(MARK_FONT_SIZE);
        assert!(
            ctx.fonts_mut(|f| f.has_glyph(&font, '\u{2039}') && f.has_glyph(&font, '\u{203a}'))
        );
    }
}
