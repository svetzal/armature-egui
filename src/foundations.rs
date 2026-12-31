//! Armature's design tokens as typed values, and their installation into egui.
//!
//! Colour roles carry Armature's token names without the `--armature-` prefix
//! (`--armature-control-border` is [`Palette::control_border`]). Measurements
//! are in egui points, converted from Armature's defaults at 16px per rem.
//!
//! [`install`] also installs Barlow, Armature's typeface, at its two weights:
//! 400 for running text and 600 for [`emphasis`]. The font files are bundled
//! under the SIL Open Font License 1.1.

use egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Id, Stroke, Style, TextStyle,
    Ui, Visuals,
};
use std::sync::Arc;

/// `--armature-space-1`: the smallest inset, such as a search input's block padding.
pub const SPACE_1: f32 = 4.0;

/// `--armature-space-2`: compact gap or inset.
pub const SPACE_2: f32 = 8.0;
/// `--armature-space-3`: gap between closely related controls.
pub const SPACE_3: f32 = 12.0;
/// `--armature-space-4`: default content gap or inset.
pub const SPACE_4: f32 = 16.0;
/// `--armature-space-6`: gap between content groups.
pub const SPACE_6: f32 = 24.0;
/// `--armature-space-half`: the inset above and below a badge's label.
pub const SPACE_HALF: f32 = 2.0;
/// `--armature-space-control`: button inset and icon gap.
pub const SPACE_CONTROL: f32 = 6.0;
/// `--armature-space-input`: input and chip inset.
pub const SPACE_INPUT: f32 = 7.0;
/// `--armature-space-detail`: fact gap, input inset and heading inset.
pub const SPACE_DETAIL: f32 = 10.0;
/// `--armature-space-notice`: notice vertical inset.
pub const SPACE_NOTICE: f32 = 11.0;
/// `--armature-space-nav`: vertical padding of a navigation link.
pub const SPACE_NAV: f32 = 9.0;
/// `--armature-space-rail-gap`: gap between the side navigation's parts and links.
pub const SPACE_RAIL_GAP: f32 = 5.0;
/// `--armature-space-shell`: the gutter between the page's content and the
/// window's edges, which dialogs and toasts keep too.
pub const SPACE_SHELL: f32 = 28.0;
/// `--armature-space-top-bar`: vertical padding of the top bar.
pub const SPACE_TOP_BAR: f32 = 15.0;
/// `--armature-space-text`: notice horizontal inset.
pub const SPACE_TEXT: f32 = 14.0;
/// `--armature-space-panel-content`: a panel's inset.
pub const SPACE_PANEL_CONTENT: f32 = 22.0;
/// `--armature-space-panel`: record header and inspector inset.
pub const SPACE_PANEL: f32 = 20.0;

/// `--armature-radius-base`: corner radius for controls and surfaces.
pub const RADIUS_BASE: f32 = 5.0;
/// `--armature-radius-panel`: corner radius of a panel or workflow frame.
pub const RADIUS_PANEL: f32 = 6.0;
/// `--armature-radius-small`: corner radius of a badge and a small control.
pub const RADIUS_SMALL: f32 = 4.0;
/// `--armature-radius-pill`: radius that fully rounds the ends of a pill.
pub const RADIUS_PILL: f32 = 999.0;
/// `--armature-border-width`: width of a visible boundary.
pub const BORDER_WIDTH: f32 = 1.0;
/// `--armature-cue-width`: width of notice rules and selected row bars.
pub const CUE_WIDTH: f32 = 3.0;
/// `--armature-focus-width`: width of the visible focus ring.
pub const FOCUS_WIDTH: f32 = 3.0;
/// `--armature-focus-offset`: gap placing the focus ring on the surrounding surface.
pub const FOCUS_OFFSET: f32 = 3.0;

/// `--armature-control-height`: minimum height of a standard control.
pub const CONTROL_HEIGHT: f32 = 36.0;
/// `--armature-control-height-compact`: height of compact buttons and toolbar fields.
pub const CONTROL_HEIGHT_COMPACT: f32 = 32.0;
/// The tallest a table's or list's scroll region grows: Armature's twelve
/// control heights, on `.armature-table-scroll` and `.armature-list-scroll`.
pub(crate) const SCROLL_REGION_HEIGHT: f32 = CONTROL_HEIGHT * 12.0;
/// `--armature-target-size`: minimum interactive target size in either dimension.
pub const TARGET_SIZE: f32 = 24.0;
/// What `--armature-control-height` and `--armature-target-size` grow to
/// under a coarse pointer or a narrow viewport.
pub const TARGET_COARSE: f32 = 44.0;
/// The widest viewport Armature treats as narrow, `(max-width: 40rem)`:
/// at this width or less its targets grow.
pub const NARROW_VIEWPORT: f32 = 640.0;
/// `--armature-table-row-height`: minimum height of a default list or table row.
pub const ROW_HEIGHT: f32 = 44.0;
/// `--armature-table-row-height-compact`: minimum height of a compact table row.
pub const ROW_HEIGHT_COMPACT: f32 = 34.0;
/// `--armature-sort-opacity`: opacity of the sort icon on an unsorted column.
pub const SORT_OPACITY: f32 = 0.6;
/// `--armature-target-enhanced`: minimum height of a navigation link.
pub const TARGET_ENHANCED: f32 = 44.0;
/// `--armature-brand-mark-size`: height of the brand mark beside the title.
pub const BRAND_MARK_SIZE: f32 = 28.0;
/// `--armature-press-offset`: how far a pressed button or link moves down.
pub const PRESS_OFFSET: f32 = 1.0;
/// `--armature-inspector-width`: preferred width of the details column.
pub const INSPECTOR_WIDTH: f32 = 290.0;
/// `--armature-layout-min-width`: minimum region width before split regions stack.
pub const LAYOUT_MIN_WIDTH: f32 = 192.0;
/// `--armature-search-width`: preferred width of a toolbar search.
pub const SEARCH_WIDTH: f32 = 240.0;

/// `--armature-text-eyebrow`: contextual eyebrow size.
pub const TEXT_EYEBROW: f32 = 10.0;
/// `--armature-tracking-eyebrow`: contextual eyebrow letter spacing.
pub const TRACKING_EYEBROW: f32 = 1.6;
/// `--armature-text-micro`: secondary row lines and other fine print.
pub const TEXT_MICRO: f32 = 11.0;
/// `--armature-text-small`: hints, context, counts and fact labels.
pub const TEXT_SMALL: f32 = 12.0;
/// `--armature-text-control`: controls, cells and notices.
pub const TEXT_CONTROL: f32 = 13.0;
/// `--armature-text-base`: primary text.
pub const TEXT_BASE: f32 = 14.0;
/// `--armature-text-heading`: section and record headings.
pub const TEXT_HEADING: f32 = 20.0;
/// `--armature-text-large`: icon size.
pub const TEXT_LARGE: f32 = 16.0;
/// `--armature-text-page-heading`: application page heading size.
pub const TEXT_PAGE_HEADING: f32 = 30.0;
/// `--armature-text-brand`: the brand title in the side navigation.
pub const TEXT_BRAND: f32 = 24.0;
/// `--armature-tracking-brand`: the brand title's letter spacing.
pub const TRACKING_BRAND: f32 = 1.0;
/// `--armature-line-height`: line height as a multiple of the text size.
pub const LINE_HEIGHT: f32 = 1.5;
/// `--armature-duration-loop`: seconds in one cycle of a looping busy
/// animation, such as a spinner's turn.
pub const DURATION_LOOP: f64 = 1.0;
/// `--armature-chevron-size`: the side of the square whose two edges draw a
/// chevron.
pub const CHEVRON_SIZE: f32 = 5.0;

/// A spacing token as egui's whole-point [`egui::Margin`] value.
///
/// Every spacing token is a small whole number of points, so the cast keeps
/// its value exactly.
#[allow(clippy::cast_possible_truncation)]
pub(crate) const fn margin(points: f32) -> i8 {
    points as i8
}

/// `from` mixed with `amount` (0 to 1) of `to`, as CSS `color-mix` in sRGB.
pub(crate) fn mix(from: Color32, to: Color32, amount: f32) -> Color32 {
    let channel = |a: u8, b: u8| {
        let mixed = f32::from(a) * (1.0 - amount) + f32::from(b) * amount;
        // The mix of two channels stays within 0 to 255.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let mixed = mixed.round() as u8;
        mixed
    };
    Color32::from_rgb(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
    )
}

/// Leave `amount` points between the item above and the next one, counting
/// the item spacing egui has already left below the item above.
pub(crate) fn gap(ui: &mut egui::Ui, amount: f32) {
    ui.add_space((amount - ui.spacing().item_spacing.y).max(0.0));
}

/// The colour roles of one appearance, light or dark.
///
/// Every field is an Armature colour token. The doc comment of each field is
/// the role Armature's token contract gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Primary text on content surfaces.
    pub ink: Color32,
    /// Secondary text that remains readable on content surfaces.
    pub muted: Color32,
    /// Emphasised text and links on content surfaces.
    pub accent: Color32,
    /// Text on an accent-filled control.
    pub on_accent: Color32,
    /// Primary content surface.
    pub paper: Color32,
    /// Page surface behind content.
    pub canvas: Color32,
    /// Decorative separators that do not convey state.
    pub line: Color32,
    /// Boundary of an interactive control.
    pub control_border: Color32,
    /// Boundary of an editable input.
    pub input_border: Color32,
    /// Visible keyboard focus ring.
    pub focus: Color32,
    /// Surface for success feedback accompanied by a text label.
    pub success_bg: Color32,
    /// Surface for warning feedback accompanied by a text label.
    pub warning_bg: Color32,
    /// Surface for error feedback accompanied by a text label.
    pub error_bg: Color32,
    /// Text and symbol emphasising success feedback.
    pub success_emphasis: Color32,
    /// Text and symbol emphasising warning feedback.
    pub warning_emphasis: Color32,
    /// Text and symbol emphasising error feedback.
    pub error_emphasis: Color32,
    /// Alternating row surface.
    pub stripe: Color32,
    /// Surface of a hovered item.
    pub hover: Color32,
    /// Surface of a selected item.
    pub selected: Color32,
    /// Non-text outline or marker identifying a selected item.
    pub selected_cue: Color32,
    /// Surface behind an image or its placeholder.
    pub image_backdrop: Color32,
    /// Sunken surface behind a group of choices, such as a toggle track.
    pub recessed: Color32,
    /// Translucent shadow beneath a raised surface; it never marks state alone.
    pub shadow: Color32,
    /// The navigation rail's deep surface.
    pub rail_surface: Color32,
    /// Primary text on the rail.
    pub rail_text: Color32,
    /// Secondary text on the rail.
    pub rail_muted: Color32,
    /// Decorative divider on the rail.
    pub rail_divider: Color32,
    /// Surface of the current page's pill on the rail.
    pub rail_current_surface: Color32,
    /// Text of the current page's pill.
    pub rail_current_text: Color32,
    /// Focus ring against the rail.
    pub rail_focus: Color32,
    /// Focus ring inside the pale current pill.
    pub rail_current_focus: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

const fn translucent(rgb: u32, alpha: u8) -> Color32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color32::from_rgba_unmultiplied_const(r, g, b, alpha)
}

impl Palette {
    /// Armature's default light palette.
    pub const LIGHT: Self = Self {
        ink: hex(0x0023_3b34),
        muted: hex(0x0058_695e),
        accent: hex(0x0024_5e49),
        on_accent: hex(0x00ff_fefb),
        paper: hex(0x00ff_fefb),
        canvas: hex(0x00f4_f2e9),
        line: hex(0x00c5_cfc2),
        control_border: hex(0x0068_7c6c),
        input_border: hex(0x0068_7c6c),
        focus: hex(0x0084_5600),
        success_bg: hex(0x00e6_efe2),
        warning_bg: hex(0x00fb_efd6),
        error_bg: hex(0x00fa_e6e0),
        success_emphasis: hex(0x002d_5a3b),
        warning_emphasis: hex(0x006b_4f12),
        error_emphasis: hex(0x009c_3b2f),
        stripe: hex(0x00f7_f8f2),
        hover: hex(0x00ed_f2e7),
        selected: hex(0x00e2_ecd9),
        selected_cue: hex(0x0024_5e49),
        image_backdrop: hex(0x00fa_faf8),
        recessed: hex(0x00eb_e9df),
        // Armature: ink mixed 24% with transparent.
        shadow: translucent(0x0023_3b34, 61),
        rail_surface: hex(0x0017_3c32),
        rail_text: hex(0x00de_eadf),
        rail_muted: hex(0x00c1_d0c4),
        rail_divider: hex(0x0049_6256),
        rail_current_surface: hex(0x00e4_eddb),
        rail_current_text: hex(0x0016_3d30),
        rail_focus: hex(0x00f1_bf64),
        rail_current_focus: hex(0x0084_5600),
    };

    /// Armature's default dark palette.
    pub const DARK: Self = Self {
        ink: hex(0x00e1_eadf),
        muted: hex(0x00bb_ccbc),
        accent: hex(0x00a8_d3b4),
        on_accent: hex(0x0017_2a23),
        paper: hex(0x0020_382f),
        canvas: hex(0x0017_2a23),
        line: hex(0x0065_7a6b),
        control_border: hex(0x009a_af9f),
        input_border: hex(0x009a_af9f),
        focus: hex(0x00f1_bf64),
        success_bg: hex(0x0029_4a36),
        warning_bg: hex(0x0051_4329),
        error_bg: hex(0x0055_332f),
        success_emphasis: hex(0x00b5_dcbf),
        warning_emphasis: hex(0x00f0_d08f),
        error_emphasis: hex(0x00f4_b3a7),
        stripe: hex(0x0024_3d32),
        hover: hex(0x0030_4f3e),
        selected: hex(0x0036_5c43),
        selected_cue: hex(0x00a8_d3b4),
        image_backdrop: hex(0x001c_3229),
        recessed: hex(0x0014_2620),
        // Armature: recessed mixed 90% with transparent.
        shadow: translucent(0x0014_2620, 230),
        // The rail keeps its colours in both themes.
        ..Self::LIGHT
    };

    /// Every pairing Armature's token contract requires, with its minimum
    /// contrast ratio, that this palette does not meet.
    ///
    /// Use it to check a palette with your own brand colours before you
    /// install it. An empty list means the palette meets the contract.
    ///
    /// ```
    /// use armature_egui::foundations::Palette;
    ///
    /// assert!(Palette::LIGHT.contrast_failures().is_empty());
    ///
    /// let faint = Palette { muted: Palette::LIGHT.line, ..Palette::LIGHT };
    /// assert!(faint.contrast_failures().iter().any(|f| f.foreground == "muted"));
    /// ```
    pub fn contrast_failures(&self) -> Vec<ContrastFailure> {
        self.required_pairs()
            .into_iter()
            .filter_map(|(foreground, background, minimum)| {
                let ratio = contrast_ratio(foreground.1, background.1);
                (ratio < minimum).then_some(ContrastFailure {
                    foreground: foreground.0,
                    background: background.0,
                    ratio,
                    minimum,
                })
            })
            .collect()
    }

    fn required_pairs(&self) -> Vec<(Role, Role, f64)> {
        const TEXT: f64 = 4.5;
        const NON_TEXT: f64 = 3.0;
        let surfaces = [
            ("paper", self.paper),
            ("canvas", self.canvas),
            ("stripe", self.stripe),
            ("hover", self.hover),
            ("selected", self.selected),
            ("image-backdrop", self.image_backdrop),
            ("success-bg", self.success_bg),
            ("warning-bg", self.warning_bg),
            ("error-bg", self.error_bg),
            ("recessed", self.recessed),
        ];
        let on_every_surface = [
            (("ink", self.ink), TEXT),
            (("muted", self.muted), TEXT),
            (("accent", self.accent), TEXT),
            (("control-border", self.control_border), NON_TEXT),
            (("input-border", self.input_border), NON_TEXT),
            (("focus", self.focus), NON_TEXT),
            (("selected-cue", self.selected_cue), NON_TEXT),
        ];
        let mut pairs: Vec<(Role, Role, f64)> = on_every_surface
            .iter()
            .flat_map(|&(foreground, minimum)| {
                surfaces.iter().map(move |&background| (foreground, background, minimum))
            })
            .collect();
        pairs.extend([
            (("on-accent", self.on_accent), ("accent", self.accent), TEXT),
            (
                ("success-emphasis", self.success_emphasis),
                ("success-bg", self.success_bg),
                TEXT,
            ),
            (
                ("warning-emphasis", self.warning_emphasis),
                ("warning-bg", self.warning_bg),
                TEXT,
            ),
            // The notice's tone icon stands on the host's surface.
            (("success-emphasis", self.success_emphasis), ("paper", self.paper), NON_TEXT),
            (("success-emphasis", self.success_emphasis), ("canvas", self.canvas), NON_TEXT),
            (("warning-emphasis", self.warning_emphasis), ("paper", self.paper), NON_TEXT),
            (("warning-emphasis", self.warning_emphasis), ("canvas", self.canvas), NON_TEXT),
            (("error-emphasis", self.error_emphasis), ("error-bg", self.error_bg), TEXT),
            (("error-emphasis", self.error_emphasis), ("paper", self.paper), TEXT),
            (("error-emphasis", self.error_emphasis), ("canvas", self.canvas), TEXT),
            (("rail-text", self.rail_text), ("rail-surface", self.rail_surface), TEXT),
            (("rail-muted", self.rail_muted), ("rail-surface", self.rail_surface), TEXT),
            (
                ("rail-current-text", self.rail_current_text),
                ("rail-current-surface", self.rail_current_surface),
                TEXT,
            ),
            (("rail-focus", self.rail_focus), ("rail-surface", self.rail_surface), NON_TEXT),
            (
                ("rail-current-focus", self.rail_current_focus),
                ("rail-current-surface", self.rail_current_surface),
                NON_TEXT,
            ),
        ]);
        pairs
    }
}

type Role = (&'static str, Color32);

/// A required colour pairing that a palette does not meet.
#[derive(Clone, Debug, PartialEq)]
pub struct ContrastFailure {
    /// The Armature role name of the foreground, such as `"muted"`.
    pub foreground: &'static str,
    /// The Armature role name of the background, such as `"paper"`.
    pub background: &'static str,
    /// The WCAG contrast ratio the palette gives this pair.
    pub ratio: f64,
    /// The ratio Armature's contract requires.
    pub minimum: f64,
}

/// The WCAG 2 contrast ratio of two opaque colours, from 1.0 to 21.0.
pub fn contrast_ratio(a: Color32, b: Color32) -> f64 {
    let (lighter, darker) = {
        let (la, lb) = (relative_luminance(a), relative_luminance(b));
        if la >= lb { (la, lb) } else { (lb, la) }
    };
    (lighter + 0.05) / (darker + 0.05)
}

fn relative_luminance(colour: Color32) -> f64 {
    let channel = |value: u8| {
        let srgb = f64::from(value) / 255.0;
        if srgb <= 0.040_45 {
            srgb / 12.92
        } else {
            ((srgb + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(colour.r()) + 0.7152 * channel(colour.g()) + 0.0722 * channel(colour.b())
}

/// The light and dark palettes an application uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// Colours used while egui shows its light appearance.
    pub light: Palette,
    /// Colours used while egui shows its dark appearance.
    pub dark: Palette,
}

impl Default for Theme {
    /// Armature's default light and dark palettes.
    fn default() -> Self {
        Self {
            light: Palette::LIGHT,
            dark: Palette::DARK,
        }
    }
}

impl Theme {
    /// The palette for one of egui's appearances.
    pub fn palette(&self, appearance: egui::Theme) -> Palette {
        match appearance {
            egui::Theme::Light => self.light,
            egui::Theme::Dark => self.dark,
        }
    }
}

fn theme_id() -> Id {
    Id::unique("armature_egui::Theme")
}

/// The font data name of Barlow at weight 400.
const BARLOW: &str = "Barlow";
/// The font data name of Barlow at weight 600.
const BARLOW_EMPHASIS: &str = "Barlow SemiBold";
/// The family [`emphasis`] text uses: Barlow 600, then the proportional fonts.
const EMPHASIS_FAMILY: &str = "armature-emphasis";
/// The font data name of Barlow at weight 400 with tabular figures.
const BARLOW_TABULAR: &str = "Barlow Tabular";
/// The font data name of Barlow at weight 600 with tabular figures.
const BARLOW_TABULAR_EMPHASIS: &str = "Barlow Tabular SemiBold";
/// The family [`tabular`] gives regular text: Barlow Tabular 400, then the
/// proportional fonts.
const TABULAR_FAMILY: &str = "armature-tabular";
/// The family [`tabular`] gives [`emphasis`] text: Barlow Tabular 600, then
/// the proportional fonts.
const TABULAR_EMPHASIS_FAMILY: &str = "armature-tabular-emphasis";

/// Add Barlow to `fonts`: first in the proportional family, and first in the
/// emphasis and both tabular families, ahead of every proportional fallback.
fn with_barlow(mut fonts: FontDefinitions) -> FontDefinitions {
    fonts.font_data.insert(
        BARLOW.into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Barlow-400.ttf"))),
    );
    fonts.font_data.insert(
        BARLOW_EMPHASIS.into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Barlow-600.ttf"))),
    );
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.retain(|name| name != BARLOW);
    proportional.insert(0, BARLOW.into());
    let proportional = proportional.clone();
    let ahead_of_proportional = |first: &str| {
        std::iter::once(first.to_owned()).chain(proportional.iter().cloned()).collect()
    };
    fonts
        .families
        .insert(FontFamily::Name(EMPHASIS_FAMILY.into()), ahead_of_proportional(BARLOW_EMPHASIS));
    for (name, data, family) in [
        (
            BARLOW_TABULAR,
            include_bytes!("../assets/fonts/Barlow-Tabular-400.ttf").as_slice(),
            TABULAR_FAMILY,
        ),
        (
            BARLOW_TABULAR_EMPHASIS,
            include_bytes!("../assets/fonts/Barlow-Tabular-600.ttf").as_slice(),
            TABULAR_EMPHASIS_FAMILY,
        ),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(data)));
        fonts
            .families
            .insert(FontFamily::Name(family.into()), ahead_of_proportional(name));
    }
    fonts
}

/// Armature's emphasis weight (600) at `size`, for labels, titles and headings.
///
/// Before [`install`] has taken effect, or after an application replaces the
/// fonts, this is the regular proportional font, so text still draws.
pub fn emphasis(ui: &Ui, size: f32) -> FontId {
    let family = FontFamily::Name(EMPHASIS_FAMILY.into());
    if ui.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        FontId::new(size, family)
    } else {
        FontId::proportional(size)
    }
}

/// Laid-out text and the height Armature's line height gives it.
pub(crate) struct TextBlock {
    pub(crate) galley: Arc<egui::Galley>,
    pub(crate) height: f32,
}

/// Wrapping text at Armature's line height. The height is exact, where the
/// galley's own height is rounded to whole pixels.
pub(crate) fn text_block(
    ui: &Ui,
    text: &str,
    font_id: FontId,
    colour: Color32,
    width: f32,
) -> TextBlock {
    let line_height = font_id.size * LINE_HEIGHT;
    let format = egui::TextFormat {
        line_height: Some(line_height),
        font_id,
        color: colour,
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::single_section(text.into(), format);
    job.wrap.max_width = width;
    let galley = ui.painter().layout_job(job);
    // A row count is small, so it is exact as a float.
    #[allow(clippy::cast_precision_loss)]
    let height = galley.rows.len() as f32 * line_height;
    TextBlock { galley, height }
}

/// `font` with tabular figures, as CSS `font-variant-numeric: tabular-nums`
/// gives: every digit is as wide as every other, so figures line up in
/// columns and a changing number keeps its width. The weight stays:
/// [`emphasis`] text stays emphasised.
///
/// egui shapes no OpenType features, so Barlow's `tnum` cannot be turned on;
/// [`install`] adds copies of Barlow whose digits are its tabular figures.
/// Before [`install`] has taken effect, or after an application replaces the
/// fonts, this is `font` unchanged.
pub fn tabular(ui: &Ui, font: FontId) -> FontId {
    let emphasised = font.family == FontFamily::Name(EMPHASIS_FAMILY.into());
    let family = FontFamily::Name(
        if emphasised {
            TABULAR_EMPHASIS_FAMILY
        } else {
            TABULAR_FAMILY
        }
        .into(),
    );
    if ui.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        FontId::new(font.size, family)
    } else {
        font
    }
}

/// Whether the person points with a coarse pointer, as CSS
/// `(pointer: coarse)` asks: egui has received a touch event. egui reports
/// no pointer type, so a touch screen counts once it has been touched.
pub fn coarse_pointer(ui: &Ui) -> bool {
    ui.input(egui::InputState::has_touch_screen)
}

/// Whether Armature's targets grow: under a [`coarse_pointer`], or in a
/// viewport no wider than [`NARROW_VIEWPORT`].
pub fn enlarged_targets(ui: &Ui) -> bool {
    coarse_pointer(ui) || ui.ctx().viewport_rect().width() <= NARROW_VIEWPORT
}

/// `--armature-target-size` where `ui` draws: [`TARGET_SIZE`], or
/// [`TARGET_COARSE`] when [`enlarged_targets`].
pub fn target_size(ui: &Ui) -> f32 {
    if enlarged_targets(ui) {
        TARGET_COARSE
    } else {
        TARGET_SIZE
    }
}

/// Whether motion is reduced where `ui` draws, as CSS
/// `(prefers-reduced-motion: reduce)` asks: egui's
/// [`egui::Style::animation_time`] is zero. egui does not read the
/// platform's setting, so an application that follows it sets the
/// animation time to zero. Looping animations then stand still.
pub fn reduced_motion(ui: &Ui) -> bool {
    ui.style().animation_time <= 0.0
}

/// `--armature-control-height` where `ui` draws: [`CONTROL_HEIGHT`], or
/// [`TARGET_COARSE`] when [`enlarged_targets`].
pub fn control_height(ui: &Ui) -> f32 {
    if enlarged_targets(ui) {
        TARGET_COARSE
    } else {
        CONTROL_HEIGHT
    }
}

/// The height of a compact control where `ui` draws: one
/// [`CONTROL_HEIGHT_COMPACT`] tall, and never under the [`target_size`].
pub fn compact_control(ui: &Ui) -> f32 {
    CONTROL_HEIGHT_COMPACT.max(target_size(ui))
}

/// Install a theme into egui: its palettes, Barlow, Armature's type scale and
/// spacing, and a style for each of egui's light and dark appearances.
///
/// Call it once when the application starts, and again only to change
/// palettes. It adds Barlow to the fonts egui already has, so fonts an
/// application installed earlier stay as fallbacks; fonts set afterwards
/// replace Barlow. Choose the appearance with [`egui::Context::set_theme`]; with
/// [`egui::ThemePreference::System`], egui follows the platform and each
/// appearance keeps its Armature style.
///
/// It also stops egui moving the focus to the nearest widget in an arrow
/// key's direction, as a browser does not: the arrow keys move the focus only
/// inside a composite widget that sets them, such as a radio group, tabs or a
/// tree, and move the caret in a text input. Draw the user interface with
/// [`egui::Context::run_ui`] or [`egui::Context::run_pass`], as eframe and
/// `egui_kittest` do, so the hook that stops it runs each pass.
pub fn install(ctx: &Context, theme: Theme) {
    ctx.add_plugin(crate::keys::ArrowsStay);
    ctx.data_mut(|data| data.insert_temp(theme_id(), theme));
    ctx.set_fonts(with_barlow(ctx.fonts(|fonts| fonts.definitions().clone())));
    for appearance in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.set_style_of(appearance, style(appearance, theme.palette(appearance)));
    }
}

/// The palette for the appearance this `Ui` currently shows.
///
/// Before [`install`] is called this is Armature's default palette.
pub fn palette(ui: &Ui) -> Palette {
    let theme = ui.ctx().data(|data| data.get_temp::<Theme>(theme_id())).unwrap_or_default();
    let appearance = if ui.visuals().dark_mode {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    theme.palette(appearance)
}

fn style(appearance: egui::Theme, p: Palette) -> Style {
    let mut style = Style {
        text_styles: [
            (TextStyle::Heading, FontId::new(TEXT_HEADING, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(TEXT_BASE, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(TEXT_CONTROL, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(TEXT_SMALL, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(TEXT_CONTROL, FontFamily::Monospace)),
        ]
        .into(),
        visuals: match appearance {
            egui::Theme::Light => Visuals::light(),
            egui::Theme::Dark => Visuals::dark(),
        },
        ..Style::default()
    };
    style.spacing.item_spacing = egui::vec2(SPACE_2, SPACE_2);
    style.spacing.button_padding = egui::vec2(SPACE_3, SPACE_CONTROL);
    style.spacing.interact_size.y = CONTROL_HEIGHT_COMPACT;

    let visuals = &mut style.visuals;
    visuals.override_text_color = Some(p.ink);
    visuals.panel_fill = p.canvas;
    visuals.window_fill = p.paper;
    visuals.extreme_bg_color = p.paper;
    visuals.text_edit_bg_color = Some(p.paper);
    visuals.faint_bg_color = p.stripe;
    visuals.selection.bg_fill = p.selected;
    visuals.selection.stroke = Stroke::new(BORDER_WIDTH, p.ink);
    visuals.text_cursor.stroke = Stroke::new(2.0, p.ink);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(BORDER_WIDTH, p.line);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(BORDER_WIDTH, p.ink);
    for (widget, fill) in [
        (&mut visuals.widgets.inactive, p.paper),
        (&mut visuals.widgets.hovered, p.hover),
        (&mut visuals.widgets.active, p.selected),
        (&mut visuals.widgets.open, p.selected),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(BORDER_WIDTH, p.control_border);
        widget.fg_stroke = Stroke::new(BORDER_WIDTH, p.ink);
        widget.corner_radius = RADIUS_BASE.into();
        widget.expansion = 0.0;
    }
    style
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_blends_each_channel_like_css_color_mix() {
        let white = Color32::from_rgb(255, 255, 255);
        let black = Color32::from_rgb(0, 0, 0);
        assert_eq!(mix(white, black, 0.05), Color32::from_rgb(242, 242, 242));
        assert_eq!(mix(white, black, 0.0), white);
    }

    #[test]
    fn armature_default_palettes_meet_the_contrast_contract() {
        assert_eq!(Palette::LIGHT.contrast_failures(), vec![]);
        assert_eq!(Palette::DARK.contrast_failures(), vec![]);
    }

    #[test]
    fn a_palette_that_breaks_a_required_pair_names_it() {
        let palette = Palette {
            focus: Palette::LIGHT.canvas,
            ..Palette::LIGHT
        };
        let failure = palette
            .contrast_failures()
            .into_iter()
            .find(|failure| failure.foreground == "focus" && failure.background == "paper")
            .expect("focus on paper fails");
        assert!(failure.ratio < failure.minimum);
        assert!((failure.minimum - 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn rail_text_and_focus_are_held_to_the_rail_surfaces() {
        let faint = Palette {
            rail_muted: Palette::LIGHT.rail_divider,
            rail_current_focus: Palette::LIGHT.rail_current_surface,
            ..Palette::LIGHT
        };
        let failures = faint.contrast_failures();
        let pairs: Vec<_> =
            failures.iter().map(|f| (f.foreground, f.background, f.minimum)).collect();
        assert_eq!(
            pairs,
            [
                ("rail-muted", "rail-surface", 4.5),
                ("rail-current-focus", "rail-current-surface", 3.0)
            ]
        );
    }

    #[test]
    fn the_rail_keeps_its_colours_in_the_dark_palette() {
        let (light, dark) = (Palette::LIGHT, Palette::DARK);
        assert_eq!(
            [
                dark.rail_surface,
                dark.rail_text,
                dark.rail_current_surface,
                dark.rail_focus
            ],
            [
                light.rail_surface,
                light.rail_text,
                light.rail_current_surface,
                light.rail_focus
            ]
        );
        assert_ne!(dark.paper, light.paper, "the rest of the palette changes");
    }

    #[test]
    fn contrast_ratio_spans_one_to_twenty_one() {
        assert!((contrast_ratio(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(Color32::WHITE, Color32::BLACK) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(Color32::GRAY, Color32::GRAY) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn installed_palette_follows_the_appearance_egui_shows() {
        let ctx = Context::default();
        let custom = Theme {
            light: Palette {
                accent: Color32::from_rgb(0, 0, 120),
                ..Palette::LIGHT
            },
            dark: Palette::DARK,
        };
        install(&ctx, custom);
        for (appearance, expected) in [
            (egui::Theme::Light, custom.light),
            (egui::Theme::Dark, custom.dark),
        ] {
            ctx.set_theme(appearance);
            let mut seen = None;
            ctx.run_ui(egui::RawInput::default(), |ui| seen = Some(palette(ui)))
                .drop_without_applying_deltas();
            assert_eq!(seen, Some(expected));
            assert_eq!(ctx.style_of(appearance).visuals.panel_fill, expected.canvas);
        }
    }

    #[test]
    fn barlow_leads_the_proportional_and_emphasis_families_once() {
        let fonts = with_barlow(with_barlow(FontDefinitions::default()));
        let proportional = &fonts.families[&FontFamily::Proportional];
        assert_eq!(proportional[0], BARLOW);
        assert_eq!(proportional.iter().filter(|name| *name == BARLOW).count(), 1);
        let emphasis = &fonts.families[&FontFamily::Name(EMPHASIS_FAMILY.into())];
        assert_eq!(emphasis[0], BARLOW_EMPHASIS);
        assert_eq!(emphasis[1..], proportional[..]);
    }

    #[test]
    fn emphasis_uses_barlow_semibold_once_installed() {
        let ctx = Context::default();
        let mut before = None;
        ctx.run_ui(egui::RawInput::default(), |ui| before = Some(emphasis(ui, 13.0)))
            .drop_without_applying_deltas();
        assert_eq!(before, Some(FontId::proportional(13.0)));

        install(&ctx, Theme::default());
        let mut after = None;
        ctx.run_ui(egui::RawInput::default(), |ui| after = Some(emphasis(ui, 13.0)))
            .drop_without_applying_deltas();
        assert_eq!(after, Some(FontId::new(13.0, FontFamily::Name(EMPHASIS_FAMILY.into()))));
    }

    #[test]
    fn palette_defaults_to_armature_before_install() {
        let ctx = Context::default();
        ctx.set_theme(egui::Theme::Dark);
        let mut seen = None;
        ctx.run_ui(egui::RawInput::default(), |ui| seen = Some(palette(ui)))
            .drop_without_applying_deltas();
        assert_eq!(seen, Some(Palette::DARK));
    }
}
