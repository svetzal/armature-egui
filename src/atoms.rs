//! Single controls and text treatments that compose nothing else.
//!
//! [`Paragraph`] is body text. Use it for your own words inside panels,
//! dialogs, sheets and notices, where [`Ui::label`](egui::Ui::label) would
//! wrap at egui's font height instead of Armature's line height.

mod accessible_name;
mod button;
pub use button::{Button, ButtonVariant, button};
mod disclosure;
pub use disclosure::disclosure;
pub(crate) use disclosure::{DISCLOSURE_INDENT, disclosure_in};
mod eyebrow;
pub use eyebrow::eyebrow;
pub(crate) use eyebrow::eyebrow_in;
mod icon;
pub use icon::icon;
mod input;
pub use input::{Input, InputType};
mod label;
pub use label::label;
mod link;
pub use link::link;
pub(crate) use link::{activate_as_link, finish_link, link_galley, link_size};
mod menu_item;
pub use menu_item::MenuItem;
mod meter;
pub use meter::Meter;
mod multi_select;
pub use multi_select::MultiSelect;
mod paint;
pub(crate) use paint::{
    DASH, dashed_rounded, dashed_rounded_shapes, focus_around, focus_inside, focus_outline,
    focus_outline_on, focus_ring, full_opacity, invalid_stroke,
};
mod paragraph;
pub use paragraph::Paragraph;
mod progress;
pub use progress::Progress;
mod select;
pub use select::{OptionGroup, Select, SelectOutput};
mod spinner;
pub use spinner::Spinner;
pub(crate) use spinner::paint_ring;
mod status;
pub use status::{Tone, status};
mod tab;
pub use tab::Tab;
mod timestamp;
pub(crate) use timestamp::show_words_in;
pub use timestamp::{Timestamp, TimestampFormat, TimestampWords};
mod words_row;
