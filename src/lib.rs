//! Accessible [egui] components that share the [Armature] design system's
//! token roles, component names and observable behaviour.
//!
//! Armature is a Phoenix component library. This crate shares its contract,
//! not its code: each component keeps egui's natural API. Components take
//! `&mut Ui`, accept closures for content, and return a [`egui::Response`]
//! or a value saying what the person asked for. The application owns its
//! data, its selection and its filtering.
//!
//! The modules follow Armature's levels:
//!
//! - [`foundations`]: colour palettes, measurements and their installation.
//! - [`atoms`]: single controls, the eyebrow label, body text, progress and
//!   meters.
//! - [`icons`]: Armature's base icon set, drawn as vectors.
//! - [`layouts`]: stack, cluster, grid and split, which arrange children, a
//!   split with a separator that resizes its panes, and
//!   the nav layout.
//! - [`molecules`]: page headings, fields, sliders, notices, the theme switch, list rows,
//!   messages, traces and empty states.
//! - [`organisms`]: side and grouped navigation, the top bar, menus, dialogs,
//!   sheets, tabs, toasts, the data table, the tree view, the treegrid, the
//!   feed, the conversation, attachments and the composer.
//! - [`templates`]: the application shell, and complete workflows, such as a
//!   searchable list with details.
//!
//! ```no_run
//! use armature_egui::{foundations, molecules};
//!
//! fn setup(ctx: &egui::Context) {
//!     foundations::install(ctx, foundations::Theme::default());
//! }
//!
//! fn draw(ui: &mut egui::Ui) {
//!     let heading = molecules::PageHeading::new("Records").eyebrow("Library");
//!     molecules::page_heading(ui, &heading, |_| ());
//! }
//! ```
//!
//! Draw your own words inside panels, dialogs, sheets and notices with
//! [`atoms::Paragraph`]. It wraps at Armature's 1.5 line height; egui has no
//! line height for a whole `Ui`, so [`egui::Ui::label`] wraps at the font's
//! own height.
//!
//! [Armature]: https://hex.pm/packages/armature

mod a11y;
pub mod atoms;
pub mod dates;
pub mod foundations;
pub mod icons;
mod keys;
pub mod layouts;
mod listbox;
mod modal;
pub mod molecules;
pub mod organisms;
mod segmented;
mod table;
pub mod templates;

/// Compiles and runs the README's examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
