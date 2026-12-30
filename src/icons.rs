//! Armature's base icon set: stroked glyphs vendored from Lucide, drawn as
//! vectors with egui's painter.

use egui::{Color32, Painter, Pos2, Rect, Stroke};

/// The Lucide glyphs, one per line: a name, a tab, and SVG markup.
const GLYPHS: &str = include_str!("../assets/icons/lucide.txt");

/// A decorative glyph: one of the base set, or the application's own,
/// written as SVG markup the way the base set is.
///
/// An [`Icon`] becomes a glyph wherever one is taken, so most callers name a
/// base-set icon and never write `Glyph`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms;
/// use armature_egui::icons::{Glyph, Icon};
///
/// atoms::icon(ui, Icon::Plus);
/// atoms::icon(ui, Glyph::Svg(r#"<path d="M4 12h16" /><circle cx="12" cy="12" r="3" />"#));
/// # });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph<'a> {
    /// A glyph from the base set.
    Icon(Icon),
    /// The application's own glyph, Armature's inline SVG icon: the inner
    /// markup of a 24 by 24 Lucide-style SVG, drawn stroked 2 wide with round
    /// caps in the text colour, as Armature draws it in `currentColor`. Its
    /// `path` (with every command), `circle`, `line` and `rect` elements are
    /// drawn as outlines; any other element, and any fill, is not drawn.
    Svg(&'a str),
}

impl From<Icon> for Glyph<'_> {
    fn from(icon: Icon) -> Self {
        Self::Icon(icon)
    }
}

impl Glyph<'_> {
    /// The glyph's outlines in its 24 by 24 drawing space.
    fn outlines(self) -> Vec<Outline> {
        match self {
            Self::Icon(icon) => icon.outlines(),
            Self::Svg(markup) => outlines(markup),
        }
    }
}

/// A glyph from Armature's base icon set, named as in Lucide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    /// Lucide `arrow-down`.
    ArrowDown,
    /// Lucide `arrow-up`.
    ArrowUp,
    /// Lucide `arrow-up-down`.
    ArrowUpDown,
    /// Lucide `calendar`.
    Calendar,
    /// Lucide `check`.
    Check,
    /// Lucide `chevron-down`.
    ChevronDown,
    /// Lucide `chevron-left`.
    ChevronLeft,
    /// Lucide `chevron-right`.
    ChevronRight,
    /// Lucide `chevron-up`.
    ChevronUp,
    /// Lucide `circle-alert`.
    CircleAlert,
    /// Lucide `circle-check`.
    CircleCheck,
    /// Lucide `copy`.
    Copy,
    /// Lucide `download`.
    Download,
    /// Lucide `ellipsis`.
    Ellipsis,
    /// Lucide `ellipsis-vertical`.
    EllipsisVertical,
    /// Lucide `external-link`.
    ExternalLink,
    /// Lucide `eye`.
    Eye,
    /// Lucide `eye-off`.
    EyeOff,
    /// Lucide `file`.
    File,
    /// Lucide `funnel`.
    Funnel,
    /// Lucide `grip-vertical`.
    GripVertical,
    /// Lucide `info`.
    Info,
    /// Lucide `menu`.
    Menu,
    /// Lucide `minus`.
    Minus,
    /// Lucide `monitor`.
    Monitor,
    /// Lucide `moon`.
    Moon,
    /// Lucide `pencil`.
    Pencil,
    /// Lucide `plus`.
    Plus,
    /// Lucide `refresh-cw`.
    RefreshCw,
    /// Lucide `search`.
    Search,
    /// Lucide `settings`.
    Settings,
    /// Lucide `sun`.
    Sun,
    /// Lucide `trash-2`.
    Trash2,
    /// Lucide `triangle-alert`.
    TriangleAlert,
    /// Lucide `upload`.
    Upload,
    /// Lucide `x`.
    X,
}

impl Icon {
    /// Every glyph in the set, in Lucide name order.
    pub const ALL: [Self; 36] = [
        Self::ArrowDown,
        Self::ArrowUp,
        Self::ArrowUpDown,
        Self::Calendar,
        Self::Check,
        Self::ChevronDown,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::ChevronUp,
        Self::CircleAlert,
        Self::CircleCheck,
        Self::Copy,
        Self::Download,
        Self::Ellipsis,
        Self::EllipsisVertical,
        Self::ExternalLink,
        Self::Eye,
        Self::EyeOff,
        Self::File,
        Self::Funnel,
        Self::GripVertical,
        Self::Info,
        Self::Menu,
        Self::Minus,
        Self::Monitor,
        Self::Moon,
        Self::Pencil,
        Self::Plus,
        Self::RefreshCw,
        Self::Search,
        Self::Settings,
        Self::Sun,
        Self::Trash2,
        Self::TriangleAlert,
        Self::Upload,
        Self::X,
    ];

    /// The glyph's Lucide name, such as `"chevron-down"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::ArrowDown => "arrow-down",
            Self::ArrowUp => "arrow-up",
            Self::ArrowUpDown => "arrow-up-down",
            Self::Calendar => "calendar",
            Self::Check => "check",
            Self::ChevronDown => "chevron-down",
            Self::ChevronLeft => "chevron-left",
            Self::ChevronRight => "chevron-right",
            Self::ChevronUp => "chevron-up",
            Self::CircleAlert => "circle-alert",
            Self::CircleCheck => "circle-check",
            Self::Copy => "copy",
            Self::Download => "download",
            Self::Ellipsis => "ellipsis",
            Self::EllipsisVertical => "ellipsis-vertical",
            Self::ExternalLink => "external-link",
            Self::Eye => "eye",
            Self::EyeOff => "eye-off",
            Self::File => "file",
            Self::Funnel => "funnel",
            Self::GripVertical => "grip-vertical",
            Self::Info => "info",
            Self::Menu => "menu",
            Self::Minus => "minus",
            Self::Monitor => "monitor",
            Self::Moon => "moon",
            Self::Pencil => "pencil",
            Self::Plus => "plus",
            Self::RefreshCw => "refresh-cw",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::Sun => "sun",
            Self::Trash2 => "trash-2",
            Self::TriangleAlert => "triangle-alert",
            Self::Upload => "upload",
            Self::X => "x",
        }
    }

    /// The glyph's outlines in its 24 by 24 drawing space.
    fn outlines(self) -> Vec<Outline> {
        let name = self.name();
        GLYPHS
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('\t'))
            .map_or_default(outlines)
    }
}

/// Draw `glyph` in `rect` in `colour`, with Lucide's stroke of 2 in 24.
pub(crate) fn paint<'a>(
    painter: &Painter,
    rect: Rect,
    glyph: impl Into<Glyph<'a>>,
    colour: Color32,
) {
    let scale = rect.width().min(rect.height()) / VIEW_BOX;
    let width = STROKE * scale;
    let stroke = Stroke::new(width, colour);
    let place =
        |point: Pos2| rect.center() + (point.to_vec2() - egui::Vec2::splat(VIEW_BOX / 2.0)) * scale;
    for outline in glyph.into().outlines() {
        let points: Vec<Pos2> = outline.points.iter().map(|point| place(*point)).collect();
        if outline.closed {
            painter.add(egui::Shape::closed_line(points, stroke));
            continue;
        }
        // Lucide draws round caps: a dot for a zero-length line, and a disc
        // at each end of an open line.
        for end in [points.first(), points.last()].into_iter().flatten() {
            painter.circle_filled(*end, width / 2.0, colour);
        }
        painter.add(egui::Shape::line(points, stroke));
    }
}

/// The side of a glyph's square drawing space.
const VIEW_BOX: f32 = 24.0;
/// A glyph's stroke width in its drawing space.
const STROKE: f32 = 2.0;

/// One stroked line of a glyph, in its drawing space.
#[derive(Clone, Debug, PartialEq)]
struct Outline {
    points: Vec<Pos2>,
    closed: bool,
}

/// The outlines of the SVG elements Lucide's glyphs use: `path`, `circle`,
/// `line` and `rect`. Anything else is skipped.
fn outlines(markup: &str) -> Vec<Outline> {
    markup
        .split('<')
        .filter_map(|element| {
            let element = element.trim().trim_end_matches("/>").trim_end_matches('>');
            let (tag, attributes) = element.split_once(' ')?;
            let number = |name: &str| attribute(attributes, name).and_then(|v| v.parse().ok());
            match tag {
                "path" => Some(path(attribute(attributes, "d")?)),
                "circle" => {
                    let centre = Pos2::new(number("cx")?, number("cy")?);
                    Some(vec![circle(centre, number("r")?)])
                }
                "line" => Some(vec![Outline {
                    points: vec![
                        Pos2::new(number("x1")?, number("y1")?),
                        Pos2::new(number("x2")?, number("y2")?),
                    ],
                    closed: false,
                }]),
                "rect" => {
                    let min = Pos2::new(number("x").unwrap_or(0.0), number("y").unwrap_or(0.0));
                    let size = egui::vec2(number("width")?, number("height")?);
                    Some(vec![rounded(
                        Rect::from_min_size(min, size),
                        number("rx").unwrap_or(0.0),
                    )])
                }
                _ => None,
            }
        })
        .flatten()
        .collect()
}

/// The value of the attribute `name` in `attributes`.
fn attribute<'a>(attributes: &'a str, name: &str) -> Option<&'a str> {
    let start = attributes
        .find(&format!(" {name}=\""))
        .map(|at| at + 1)
        .or_else(|| attributes.starts_with(&format!("{name}=\"")).then_some(0))?
        + name.len()
        + 2;
    let length = attributes[start..].find('"')?;
    Some(&attributes[start..start + length])
}

/// Segments in a flattened curve or a full circle.
const CURVE_STEPS: usize = 12;

/// A circle as a closed outline.
fn circle(centre: Pos2, radius: f32) -> Outline {
    Outline {
        points: (0..CURVE_STEPS * 2)
            .map(|step| centre + turn(step, CURVE_STEPS * 2) * radius)
            .collect(),
        closed: true,
    }
}

/// The unit vector `step` steps of `steps` round a full turn.
#[allow(
    clippy::cast_precision_loss,
    reason = "a step count is small, so it is exact as a float"
)]
fn turn(step: usize, steps: usize) -> egui::Vec2 {
    egui::Vec2::angled(std::f32::consts::TAU * step as f32 / steps as f32)
}

/// A rectangle with corners of radius `radius` as a closed outline.
fn rounded(rect: Rect, radius: f32) -> Outline {
    let radius = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    if radius <= 0.0 {
        let points = vec![
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
        return Outline {
            points,
            closed: true,
        };
    }
    let inner = rect.shrink(radius);
    let corners = [
        inner.right_bottom(),
        inner.left_bottom(),
        inner.left_top(),
        inner.right_top(),
    ];
    let quarter = CURVE_STEPS / 2;
    let points = corners
        .iter()
        .enumerate()
        .flat_map(|(corner, centre)| {
            (0..=quarter)
                .map(move |step| *centre + turn(corner * quarter + step, quarter * 4) * radius)
        })
        .collect();
    Outline {
        points,
        closed: true,
    }
}

/// Lexes SVG path data: command letters, numbers and single-digit arc flags.
struct PathData<'a> {
    rest: &'a str,
}

impl PathData<'_> {
    fn skip_separators(&mut self) {
        self.rest = self.rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
    }

    /// The next command letter, if the data continues with one.
    fn command(&mut self) -> Option<char> {
        self.skip_separators();
        let letter = self.rest.chars().next().filter(char::is_ascii_alphabetic)?;
        self.rest = &self.rest[1..];
        Some(letter)
    }

    /// The next number, if the data continues with one.
    fn number(&mut self) -> Option<f32> {
        self.skip_separators();
        let bytes = self.rest.as_bytes();
        let mut end = usize::from(matches!(bytes.first(), Some(b'-' | b'+')));
        let mut dot = false;
        while let Some(&byte) = bytes.get(end) {
            match byte {
                b'0'..=b'9' => end += 1,
                b'.' if !dot => {
                    dot = true;
                    end += 1;
                }
                _ => break,
            }
        }
        let value = self.rest[..end].parse().ok()?;
        self.rest = &self.rest[end..];
        Some(value)
    }

    /// The next arc flag: a single `0` or `1`.
    fn flag(&mut self) -> Option<bool> {
        self.skip_separators();
        let flag = match self.rest.as_bytes().first()? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.rest = &self.rest[1..];
        Some(flag)
    }

    fn pair(&mut self) -> Option<egui::Vec2> {
        Some(egui::vec2(self.number()?, self.number()?))
    }
}

/// The outlines of SVG path data using the commands Lucide's glyphs use:
/// M, L, H, V, C, A and Z, absolute and relative.
fn path(data: &str) -> Vec<Outline> {
    let mut lexer = PathData { rest: data };
    let mut outlines = Vec::new();
    let mut points: Vec<Pos2> = Vec::new();
    let mut at = Pos2::ZERO;
    let mut start = Pos2::ZERO;
    let mut finish = |points: &mut Vec<Pos2>, closed: bool| {
        if !points.is_empty() {
            outlines.push(Outline {
                points: std::mem::take(points),
                closed,
            });
        }
    };
    let mut command = None;
    loop {
        if let Some(next) = lexer.command() {
            command = Some(next);
        }
        let Some(letter) = command else { break };
        let relative = letter.is_ascii_lowercase();
        let origin = if relative {
            at.to_vec2()
        } else {
            egui::Vec2::ZERO
        };
        let parsed = match letter.to_ascii_uppercase() {
            'M' => lexer.pair().map(|to| {
                finish(&mut points, false);
                at = origin.to_pos2() + to;
                start = at;
                points.push(at);
                // Further pairs after a move are lines.
                command = Some(if relative { 'l' } else { 'L' });
            }),
            'L' => lexer.pair().map(|to| {
                at = origin.to_pos2() + to;
                points.push(at);
            }),
            'H' => lexer.number().map(|x| {
                at.x = if relative { at.x + x } else { x };
                points.push(at);
            }),
            'V' => lexer.number().map(|y| {
                at.y = if relative { at.y + y } else { y };
                points.push(at);
            }),
            'C' => (|| Some((lexer.pair()?, lexer.pair()?, lexer.pair()?)))().map(|(a, b, to)| {
                let (a, b, to) =
                    (origin.to_pos2() + a, origin.to_pos2() + b, origin.to_pos2() + to);
                points.extend(cubic(at, a, b, to));
                at = to;
            }),
            'A' => (|| {
                Some((lexer.pair()?, lexer.number()?, lexer.flag()?, lexer.flag()?, lexer.pair()?))
            })()
            .map(|(radii, rotation, large, sweep, to)| {
                let to = origin.to_pos2() + to;
                points.extend(arc(at, radii, rotation, large, sweep, to));
                at = to;
            }),
            'Z' => {
                finish(&mut points, true);
                at = start;
                command = None;
                Some(())
            }
            _ => None,
        };
        if parsed.is_none() {
            break;
        }
    }
    finish(&mut points, false);
    outlines
}

/// The points after `from` on the cubic Bézier curve to `to`.
#[allow(
    clippy::cast_precision_loss,
    reason = "a step count is small, so it is exact as a float"
)]
fn cubic(from: Pos2, a: Pos2, b: Pos2, to: Pos2) -> impl Iterator<Item = Pos2> {
    (1..=CURVE_STEPS).map(move |step| {
        let t = step as f32 / CURVE_STEPS as f32;
        let u = 1.0 - t;
        let point = from.to_vec2() * (u * u * u)
            + a.to_vec2() * (3.0 * u * u * t)
            + b.to_vec2() * (3.0 * u * t * t)
            + to.to_vec2() * (t * t * t);
        point.to_pos2()
    })
}

/// The points after `from` on an SVG elliptical arc to `to`, converted from
/// endpoint to centre form as the SVG specification's appendix describes.
// The step count is a small positive whole number, so its casts are exact.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)]
fn arc(
    from: Pos2,
    radii: egui::Vec2,
    rotation: f32,
    large: bool,
    sweep: bool,
    to: Pos2,
) -> Vec<Pos2> {
    let (mut rx, mut ry) = (radii.x.abs(), radii.y.abs());
    if rx == 0.0 || ry == 0.0 || from == to {
        return vec![to];
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let half = (from - to) / 2.0;
    let x1 = cos * half.x + sin * half.y;
    let y1 = -sin * half.x + cos * half.y;
    let scale = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if scale > 1.0 {
        rx *= scale.sqrt();
        ry *= scale.sqrt();
    }
    let numerator = (rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1).max(0.0);
    let denominator = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut factor = (numerator / denominator).sqrt();
    if large == sweep {
        factor = -factor;
    }
    let cx1 = factor * rx * y1 / ry;
    let cy1 = -factor * ry * x1 / rx;
    let middle = (from.to_vec2() + to.to_vec2()) / 2.0;
    let centre = egui::vec2(cos * cx1 - sin * cy1, sin * cx1 + cos * cy1) + middle;
    let angle = |x: f32, y: f32| y.atan2(x);
    let start = angle((x1 - cx1) / rx, (y1 - cy1) / ry);
    let end = angle((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let mut delta = end - start;
    if sweep && delta < 0.0 {
        delta += std::f32::consts::TAU;
    } else if !sweep && delta > 0.0 {
        delta -= std::f32::consts::TAU;
    }
    let steps = ((delta.abs() / std::f32::consts::TAU) * CURVE_STEPS as f32 * 2.0)
        .ceil()
        .max(2.0) as usize;
    (1..=steps)
        .map(|step| {
            let theta = start + delta * step as f32 / steps as f32;
            let (s, c) = theta.sin_cos();
            let local = egui::vec2(rx * c, ry * s);
            (centre + egui::vec2(cos * local.x - sin * local.y, sin * local.x + cos * local.y))
                .to_pos2()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Pos2, b: Pos2) -> bool {
        (a - b).length() < 0.01
    }

    #[test]
    fn every_glyph_has_outlines_inside_its_drawing_space() {
        for icon in Icon::ALL {
            let outlines = icon.outlines();
            assert!(!outlines.is_empty(), "{} has no outlines", icon.name());
            for point in outlines.iter().flat_map(|outline| &outline.points) {
                let inside =
                    (-0.01..=24.01).contains(&point.x) && (-0.01..=24.01).contains(&point.y);
                assert!(inside, "{} reaches {point:?}", icon.name());
            }
        }
    }

    #[test]
    fn moves_lines_and_relative_commands_follow_svg() {
        let outlines = path("M12 5v14m7-7-7 7-7-7");
        assert_eq!(outlines.len(), 2);
        assert_eq!(outlines[0].points, vec![Pos2::new(12.0, 5.0), Pos2::new(12.0, 19.0)]);
        assert_eq!(
            outlines[1].points,
            vec![
                Pos2::new(19.0, 12.0),
                Pos2::new(12.0, 19.0),
                Pos2::new(5.0, 12.0)
            ]
        );
    }

    #[test]
    fn horizontal_and_close_commands_follow_svg() {
        let outlines = path("M4 5h16V8H4z");
        assert_eq!(outlines.len(), 1);
        assert!(outlines[0].closed);
        assert_eq!(outlines[0].points.last(), Some(&Pos2::new(4.0, 8.0)));
    }

    #[test]
    fn numbers_without_separators_are_split_as_svg_reads_them() {
        let outlines = path("M.5.5l-.25-.25");
        assert_eq!(outlines[0].points, vec![Pos2::new(0.5, 0.5), Pos2::new(0.25, 0.25)]);
    }

    #[test]
    fn arcs_pass_through_the_far_side_of_their_circle() {
        let points = arc(
            Pos2::new(2.0, 12.0),
            egui::vec2(10.0, 10.0),
            0.0,
            false,
            true,
            Pos2::new(22.0, 12.0),
        );
        assert!(near(*points.last().unwrap(), Pos2::new(22.0, 12.0)));
        let centre = Pos2::new(12.0, 12.0);
        assert!(points.iter().all(|point| ((*point - centre).length() - 10.0).abs() < 0.01));
        assert!(
            points.iter().all(|point| point.y <= 12.0 + 0.01),
            "a clockwise half turn goes over the top"
        );
    }

    #[test]
    fn cubic_curves_end_at_their_end_point() {
        let points: Vec<_> =
            cubic(Pos2::ZERO, Pos2::new(0.0, 1.0), Pos2::new(1.0, 1.0), Pos2::new(1.0, 0.0))
                .collect();
        assert_eq!(points.len(), CURVE_STEPS);
        assert!(near(*points.last().unwrap(), Pos2::new(1.0, 0.0)));
    }

    #[test]
    fn circles_lines_and_rounded_rects_become_outlines() {
        let found = outlines(
            r#"<circle cx="12" cy="12" r="10" /><line x1="8" x2="16" y1="21" y2="21" /><rect width="20" height="14" x="2" y="3" rx="2" />"#,
        );
        assert_eq!(found.len(), 3);
        assert!(found[0].closed && found[2].closed && !found[1].closed);
        assert!(
            found[0]
                .points
                .iter()
                .all(|point| ((*point - Pos2::new(12.0, 12.0)).length() - 10.0).abs() < 0.01)
        );
        assert_eq!(found[1].points, vec![Pos2::new(8.0, 21.0), Pos2::new(16.0, 21.0)]);
        let bounds = Rect::from_points(&found[2].points);
        assert!(near(bounds.min, Pos2::new(2.0, 3.0)) && near(bounds.max, Pos2::new(22.0, 17.0)));
    }

    #[test]
    fn square_corners_and_unknown_elements() {
        let found = outlines(r#"<rect width="4" height="4" /><polygon points="0 0" />"#);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].points.len(), 4);
    }

    #[test]
    fn names_are_lucide_names() {
        assert_eq!(Icon::ChevronDown.name(), "chevron-down");
        assert_eq!(Icon::Trash2.name(), "trash-2");
    }
}
