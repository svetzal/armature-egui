//! Page headings, fields, feedback, choices, rows and empty states composed
//! from atoms.
//!
//! The application owns every value these show: text, selection and theme.
//! Each molecule reports what the person did and changes nothing else.

mod announcement;
pub(crate) use announcement::announce;
mod breadcrumb;
pub use breadcrumb::Breadcrumb;
mod check_row;
mod checkbox_field;
pub use checkbox_field::CheckboxField;
mod collapsible;
pub use collapsible::collapsible;
mod confirm_dialog;
pub use confirm_dialog::{ConfirmDialog, ConfirmIntent};
mod count;
pub(crate) use count::group_digits;
mod empty_state;
pub use empty_state::{EmptyStateActions, empty_state};
mod facts;
pub use facts::{Facts, facts};
mod field;
pub use field::Field;
mod field_parts;
pub(crate) use field_parts::field_messages;
mod heading;
pub(crate) use heading::expose_heading;
mod icon_button;
pub use icon_button::IconButton;
mod identifier;
pub use identifier::{Identifier, IdentifierWords};
mod list_row;
pub use list_row::ListRow;
mod message;
pub use message::{Message, message_marker};
mod multi_select_field;
pub use multi_select_field::MultiSelectField;
mod notice;
pub use notice::{NoticeWords, notice, notice_with_words, result_notice, result_notice_with_words};
mod page_heading;
pub(crate) use page_heading::page_heading_title;
pub use page_heading::{PageHeading, page_heading};
mod pagination;
pub use pagination::{Pagination, PaginationIntent, pagination};
mod radio_group;
pub use radio_group::{RadioGroup, RadioLayout, RadioOption};
mod record_header;
pub(crate) use record_header::inspector_details;
pub use record_header::{RecordHeader, record_header};
mod select_field;
pub use select_field::SelectField;
mod slider;
pub use slider::SliderField;
mod step_list;
pub use step_list::{StepList, StepListState, StepListStatus, StepListSteps, StepListWords};
mod switch_field;
pub use switch_field::SwitchField;
mod table_toolbar;
pub(crate) use table_toolbar::{
    CLEAR_LABEL, SEARCH_LABEL, SearchOptions, ToolbarActions, count_label,
};
pub use table_toolbar::{TableToolbar, TableToolbarIntent, TableToolbarResponse};
mod theme_switch;
pub use theme_switch::{ThemeSwitchLabels, theme_switch};
mod toolbar;
pub use toolbar::{Toolbar, ToolbarGroup, ToolbarUi};
mod trace;
pub use trace::{StepState, Trace, TraceSteps};

pub use crate::table::{Column as TableHeading, TableDetail, TableFrame};
