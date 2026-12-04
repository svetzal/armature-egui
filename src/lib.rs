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
//!
//! ```no_run
//! use armature_egui::foundations;
//!
//! fn setup(ctx: &egui::Context) {
//!     foundations::install(ctx, foundations::Theme::default());
//! }
//! ```
//!
//! [Armature]: https://hex.pm/packages/armature

pub mod foundations;
