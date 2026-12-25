# Changelog

All notable changes to armature-egui will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `molecules::TableFrame`, `TableHeading` and `TableDetail` support native
  table navigation with independent links, sortable headings and multiple
  open detail forms. Open rows span the columns and stay within the visible
  width. The gallery keeps drafts by record across sorting and disclosure.
  Existing `DataTable`, `Column` and inspector calls retain their APIs and
  keyboard models.
- `TableToolbar`, `ListInspector` and `TableInspector` accept
  `search_debounce`, `search_placeholder` and `search_maxlength`. Search
  stays immediate by default. Enter submits pending text and Clear cancels it.

### Fixed

- A `TreeGrid` heading reports the same column index to assistive technology
  as the cells under it. It reported one more.
- In a `DataTable` or `TreeGrid`, a heading that does not sort scrolls into
  view when the keys move the focus to it, as a sort heading does.

### Changed

- Building the crate from source requires Rust 1.101, the current stable version.

## [0.3.0] - 2026-12-09

Breaking: `molecules::empty_state` takes its title as
`impl Into<Option<&str>>`, so a title that relied on deref coercion, such
as a `&String`, no longer compiles; pass `t.as_str()`. A `&str` title
compiles unchanged. A result notice's and the toast regions' accessible
names now start with the tone words.

### Added

- `molecules::NoticeWords`, with `notice_with_words` and
  `result_notice_with_words`, for a notice's tone words in another
  language, and `ToastGroup::tone_words` for the toasts'.
- A step list's step can say its state in its own words, such as
  `StepListState::Waiting.in_words("Waiting for attention")`, a
  `StepListStatus`; the state still sets the icon, emphasis, colour,
  current step and polite status. A step can have no state (`None`): an
  ordered stage with no state words or icon and no room kept for them,
  never current. `StepListSteps::step` and `step_with_detail` take
  `impl Into<Option<StepListStatus>>`, so existing calls compile
  unchanged. `Trace` is unchanged.

### Changed

- A success, warning or error notice shows its tone icon, circle-check,
  triangle-alert or circle-alert, in the tone's emphasis colour, centred
  on the first line, and starts with "Success", "Warning" or "Error" for
  assistive technology, titled or not, so the tone never rests on colour.
  A neutral notice has neither. A result notice and the toast regions
  announce the tone words too, so their names now start with them. Toasts
  show the tone icon.
- `molecules::empty_state`'s title is optional: it takes a title or
  `None`, and existing calls with a title compile unchanged. Without a
  title, the explanation is the one message and reads in ink; after a
  title it stays muted.
- `foundations::Palette::contrast_failures` also holds the success and
  warning emphasis colours at 3:1 on paper and canvas, the surfaces a
  notice's icon stands on, as Armature's token table now does.

### Fixed

- Two empty states with actions side by side, such as in `ui.columns`, no
  longer share their measured action sizes, which kept egui discarding
  frames.

## [0.2.0] - 2026-12-09

Breaking: `molecules::RadioOption` has a new public field, `description`.
An option written as a struct literal must add `description: None`.
`RadioOption::new` and `RadioOption::disabled` are unchanged.

### Added

- `icons::Icon::GripVertical`, Lucide's `grip-vertical` from
  `lucide-static` 1.58.0, as Armature draws it.
- `atoms::Timestamp`, Armature's `timestamp` atom: a moment in words, in
  UTC, as a date, a date and time (the default) or a precise time
  (`TimestampFormat`), or relative words such as "5 minutes ago" that keep
  current by egui's input time, with the exact moment beside them in muted
  words in parentheses. It takes a `SystemTime`, a `dates::Date`, or ISO
  8601 text through `Timestamp::parse`, which shifts an offset to UTC and
  takes a moment without one as UTC; a label, the application's own
  words, recorded words that are not a moment, and "Not recorded" for no
  moment. Every word is a parameter in `TimestampWords`.
- `molecules::Identifier`, Armature's `identifier` molecule: a technical
  value shown exactly in the monospace face, wrapping anywhere. `copy`
  adds a copy button named "Copy" and what it copies; "Copied", or the
  failure words from a clipboard given to `show_with_clipboard`, shows in
  a polite status for 4 seconds.
- `molecules::StepList`, Armature's `step_list` molecule: the stages of a
  piece of work or a flow, each waiting, current, running, done or failed
  in words (`StepListState`, `StepListWords`), with optional numbers and a
  detail the application draws. The current step, or else the first
  running one, is marked as the current step.
- `organisms::DropZone`, Armature's `drop_zone` organism: a named group
  where a person drops files, with a "Choose files" button, the hint and
  the error. While files are dragged over it, it shows the selected
  surface. `DropZoneOutput` gives the files dropped on it and `choose`,
  when the application opens the platform's file chooser; egui has none.
- `organisms::ReorderableList`, Armature's `reorderable_list` organism: a
  list a person puts in order. Each item's move button is a toggle: Space,
  Enter or a click pick the item up and drop it, the Up and Down arrow
  keys, Home and End move it, and Escape, the focus leaving or a press
  elsewhere puts it back; a drag from the button does the same with a
  pointer. Each step is announced in a polite status, such as "Moved
  Invoices to position 3 of 7." A drop away from the start comes back as
  `Reordered`, and the application keeps the order. The words are
  `ReorderableListWords`.
- A radio group's options can have a description, one small muted line
  under the label that describes the radio (`RadioOption::description`),
  and the group a cards layout (`RadioGroup::layout` with
  `RadioLayout::Cards`): each option a card in equal columns at least the
  layout min width, stacking when narrow, checked by a click anywhere on
  it, with the focus ring around it. Groups that use neither draw as
  before. `RadioOption` gains the public field `description`, so an option
  written as a struct literal needs `description: None`; `RadioOption::new`
  and `RadioOption::disabled` are unchanged.

### Changed

- A message's time is drawn as a timestamp in the application's words, in
  tabular figures, as Armature's message now draws it.
- A trace's steps are drawn with the step list's row, as Armature's trace
  now is. They look and read as before.

## [0.1.0] - 2026-12-08

### Changed

- The arrow keys no longer move the focus between widgets, as in a
  browser: `foundations::install` adds an egui plugin that cancels egui's
  move to the nearest widget in an arrow's direction. The arrow keys move
  the focus only inside a composite widget that sets them, such as a radio
  group, tabs or a tree, and move the caret in a text input. Draw with
  `egui::Context::run_ui` or `run_pass`, as eframe and `egui_kittest` do.

- The parts of a field, a select field, a multiple select field, a
  checkbox field and a switch field are `--armature-space-2` apart, as
  Armature's field grid sets, whatever the layout around them. They took
  the spacing of their layout, so a field in a stack had 16 points between
  its label, control, hint and error.

- A text area's lines are Armature's 1.5 line height apart, and a text
  area of `rows` lines is as tall as a browser's: the lines, the input's
  inset and its border. Its lines were egui's font height apart, so a
  three-line text area was 60.8 points tall where a browser draws 74.5. A
  disabled text area counts its border too.

- A primary button has Armature's control border around its accent or
  error fill, as every Armature button has. It had a boundary in its fill
  colour.

- A progress bar's label wraps before its value words, as in a browser. It
  ran on one line past its container, under the value words.
- Words that wrap in a page heading's description, a fact, a result
  notice, a toast and the lost-connection toast are Armature's 1.5 line
  height apart, as in a browser. They were egui's font height apart: 17
  points at 14 and 16 at 13, where a browser draws 21 and 19.5.
- A toast's message wraps in the toast. A long message ran past the toast's
  edge on one line.

- A control in a data table's cell keeps its focus when a sort or an
  update moves its row: the cell's contents are keyed by the row. The
  control's id changed with the row's position, and the focus was lost.

- A data table's caption is a line of Armature's 1.5 line height with
  space-3 around it, its words space-3 in from the table's edge, as in a
  browser. Its words were half a focus inset nearer the edge and 2 points
  higher, with 2 more points above the headings.

- A link's wrapped lines are Armature's 1.5 line height apart, and the
  space a line wraps at is not underlined, as in a browser.
- `organisms::Dialog` and `Sheet` read Escape after their contents, so a
  control inside that takes Escape, such as an open combobox or date
  picker, keeps it from closing the dialog.
- `InputType::out_of_range` compares a time without seconds as zero
  seconds, so 10:30 and 10:30:00 are the same time. 10:30:00 was after
  10:30.
- An input's and a text area's placeholder is painted in Armature's muted
  colour, as the contract's "Text field and textarea" sets. It was egui's
  weak text colour.
- A date or time `Input` is edited in parts, as Armature's contract,
  "Number, date and time fields", sets it: year, month and day, or hours
  and minutes (and seconds when the value has them). Each part is a Tab
  stop and a spin button for assistive technology. Up and Down change the
  focused part and wrap, the year within the years of `min` and `max` and
  the day from 31 to 1 whatever the month; digits type into it and move on
  when no further digit fits, a year taking up to six; Backspace and
  Delete empty it. While a part is empty or the parts make no real date,
  the value is empty. A time shows seconds when they are not zero or the
  step is not whole minutes. An input with every part empty is muted, like
  a placeholder; once any part has a value, every part is ink. A date or
  time was typed as text.
- A single-line `Input`'s text sits in the middle of its box, as a
  browser's does. It sat 3 points high in a box one control tall, and
  higher in an enlarged target's.
- `Field`'s hint and error lines are Armature's 1.5 line height tall, 18
  points, as `CheckboxField`'s are. They were egui's default line height
  for their size.
- A `DataTable`'s headings stay in view at the top of its scroll region
  while the rows scroll, as Armature's sticky headings do, and scroll with
  the rows while the focus is in the table. They scrolled out of view.
- In a selectable `DataTable`, each row-label cell holds a button named by
  its words, as Armature's does. The grid focuses the button in place of
  the cell, and Enter, Space or a click on it selects the row. The cell
  itself took the focus.
- The spinner, the busy button's ring and the indeterminate progress bar ask
  egui for their next frame when they will have moved 2 points, between 10
  and 60 frames a second, and for none while out of sight. They asked for a
  frame at every frame the display offered. The spinner is drawn about 22
  times a second.
- `CheckboxField`'s hint and error lines are Armature's 1.5 line height
  tall, 18 points, as Armature's are. They were egui's default line height
  for their size.
- `record_header` stands 20 points in from its inline edges, as Armature's
  does, except in an inspector template's details, where it has none. It had
  no inline inset anywhere.
- `empty_state`'s actions sit in a row that wraps, each line centred, with
  8 points between actions and lines, as Armature's do. They stacked
  vertically. The closure now takes `EmptyStateActions` and adds each action
  through `add`, so the row can measure and place it.
- A selectable table's row label is at least the target size tall, as
  Armature's row button is, so a one-line selectable row is 49 points tall,
  37 when compact, as in Armature. It was 46 and 34.
- The `page_heading` title is one line of Armature's 1.5 line height per
  line, 45 points, as Armature's `h1` is. It was egui's default line height
  for its size. It takes the focus when asked to, which the app shell's skip
  link does, and draws the focus ring while it has it.
- `eyebrow` is one line of Armature's 1.5 line height tall, 15 points, as
  Armature's eyebrow is. It was egui's default line height for its size.
- `theme_switch` is a radio group named "Theme", and its choices are named
  "System", "Light" and "Dark", as the UX contract says. They were radio
  buttons named "Theme: System" and so on. Its glyphs come from the icon set.
- `Tone` moved from `molecules` to `atoms`, beside `status`, which uses it.
  `notice` takes the same `atoms::Tone`.

### Added

- `organisms::Composer` and `ComposerOutput`, Armature's `composer`, as the
  contract's "Composer" sets it: a labelled text area, where Enter sends,
  and a primary "Send" button at the inline end of a row below it. Enter,
  Ctrl+Enter and Cmd+Enter send; Shift+Enter and Alt+Enter start a new
  line. Enter while an input method composes is the input method's, and
  Enter does nothing while the message is only spaces or Send is
  disabled. A send from Send moves the focus to the box. The gallery has a
  composer that refuses a message starting with a slash.

- `molecules::Trace`, `TraceSteps` and `StepState`, Armature's `trace`, as
  the contract's "Trace" sets it: the steps behind a reply behind a
  collapsed disclosure. The steps are an ordered list, each with its title
  and its state words at the inline end, after a turning ring, the check
  icon or the circle-alert icon; a running step's words are a polite
  status. A step with details is a disclosure of its own, at the normal
  weight, and its details are small words below it. The gallery has the
  steps behind a reply.

- `organisms::Attachments`, `AttachedFile`, `FileState` and
  `AttachmentsOutput`, Armature's `attachments`, as the contract's
  "Attachments" sets it: a named group around a list of files that are
  ready, uploading or failed. A ready file's name is a link when it opens;
  an upload shows progress named "Uploading" and the name; a failed file
  has the circle-alert icon and its error words. With `removable`, every
  file has a remove button. When a file leaves while the focus is on one of
  its controls, the focus moves to the same control in its place, that
  file's first control, or the group, which then says "No files attached."
  Inside a message's note, the files take the width they need, and the
  message fits them. The gallery has files to send.

- `icons::Icon::File`, Lucide's `file` from `lucide-static` 1.58.0, as
  Armature draws it.

- `organisms::Conversation`, Armature's `conversation` organism, as the
  contract's "Conversation" sets it: a log of messages, oldest first, that
  is a polite live region and one Tab stop. With the focus on it, Up and
  Down scroll a line, Page Up, Page Down, Space and Shift+Space a page, and
  Home and End go to the oldest and newest. It opens at the newest and,
  while the reader is within the target size of it, follows new messages,
  growth and changes of size; `to_newest` sends it there. Scrolled back, a
  jump control below the log's bottom edge says "Jump to newest" or how
  many messages arrived, such as "3 new messages", and goes to the newest
  and focuses the log. Every move is instant. "Nothing has been said yet."
  when it is empty. It is at most 60% of the window's height. The gallery
  has a support chat.

- `molecules::Message` and `molecules::message_marker`, Armature's
  `message`, as the contract's "Message" sets it. `Message::start` is
  someone else's turn, on paper at the inline start, and `Message::end` the
  reader's, recessed at the inline end: a bordered surface with panel
  corners and space-3 padding, no wider than its words and at most 85% of
  the width. It reads speaker, time, words, status and note, as an Article;
  an error status is in the error emphasis colour. `show_with_note` draws
  controls, such as Retry, in the note. `message_marker` is a centred
  muted paragraph, such as a day.

- `organisms::Feed`, Armature's `feed` organism, as the contract's "Feed"
  sets it: the APG Feed. The application owns the articles, as
  `FeedArticle`s with a key and the label and description words, and draws
  each one; it says whether it has more at each end. Each article is a Tab
  stop before its controls. Page Down and Page Up move between articles and,
  past an end with more, ask for more through `FeedOutput::load` and move
  on when it arrives; Ctrl+End and Ctrl+Home leave the feed; a text input,
  select or multiple select keeps these keys. The focus or a scroll reaching an end asks once; while
  `loading` is set, the feed is busy and shows a spinner at that end. The
  articles in view keep their place as articles arrive, a feed at its end
  stays there, and the focus moves to the next article when the focused one
  leaves. "No items" when empty. A Feed node with its label and busy state,
  and Article nodes with their position, and the size once nothing more can
  load.

- `atoms::Meter`, Armature's `meter` atom, as the contract's "Meter" sets
  it: a value in a known range under its label, with the value words, the
  rounded percentage unless given, in muted tabular figures. The bar is
  space-2 tall with round ends and no border, its fill the full height, in
  ink, or in the good, fair or poor tone HTML's meter element gives the
  value's region. A Meter node with its value, bounds and value text; no
  focus and no live region.

- `molecules::SliderField`, Armature's `field` of type `range`, as the
  contract's "Slider field" sets it: the APG Slider with one thumb. The
  label row has the label and the value with its unit in tabular figures;
  the track is accent to the thumb's centre and line colour after. Right
  and Up increase the value by a step, Left and Down decrease it, Page Up
  and Page Down move a tenth of the range, Home and End go to the ends, and
  a press or drag on the track moves the thumb on the steps. It is a
  Slider node with its value, bounds, step and value text, described by its
  hint and error, invalid with the error border while it has an error, and
  takes AccessKit's set value, increment and decrement.

- `atoms::Paragraph`, body text: ink, or muted, wrapping at Armature's
  1.5 line height, in the base size or a notice's control size. egui's
  `ui.label` wraps at the font's height, so use it for your own words in
  panels, dialogs, sheets and notices. A page heading's description, a
  list inspector's empty words, and the words of result notices and toasts
  use it, as do the gallery and the examples.

- `layouts::ResizableSplit` and `SplitOutput`, Armature's split with a
  separator, as the contract's "Split with a separator" sets it: the APG
  Window Splitter between the panes of a split. The primary pane's share
  is a whole percentage, 20 to 80 in steps of 5 unless the application
  sets them; the application keeps it, and `SplitOutput::settled` reports
  each settled value, after a key or when a drag ends. The panes stack and
  the separator hides below two minimum regions and the gap.
- `organisms::TreeGrid` and `TreeGridOutput`, Armature's treegrid, as the
  contract's "Treegrid" sets it: the tree view's `TreeNode`s and
  `TreeState` in rows, with the application's cells in columns, under its
  caption unless `caption_hidden`, unstriped, at the data table's default
  density, as Armature's treegrid is. Rows and
  cells both take the focus, with one Tab stop: on a row the tree keys
  apply, in a cell the grid keys apply. It is single-select, with Enter or
  Space; the application sorts rows within each parent when a heading
  reports `TreeGridOutput::sort`. A parent not loaded is busy until its
  children arrive. "Loading", "Empty" and "No records to display." are
  parameters. A click on a chevron keeps the focus where it was, as does a
  row opening or closing above a control in a cell.
- `organisms::TreeView`, Armature's tree view, as the contract's "Tree
  view" sets it: nested `TreeNode`s the application owns, expanded and
  selected as its `TreeState` says, single-select or `multi_select`, with
  one Tab stop and the APG Tree View's keys. A parent's children can be
  `Children::NotLoaded`: expanding it asks for them in `TreeOutput::load`,
  and it is busy until they arrive. "Loading", "Empty" and "No items" are
  parameters.
- `organisms::ComboboxField` and `ComboboxOption`: Armature's combobox
  organism, as its contract section sets it. The application gives the
  options for the typed words through a closure, and the field's value is
  the option chosen with Enter or a click, never the typed words. The
  input is one Tab stop; the option in visual focus is its active
  descendant; leaving restores the chosen words or clears an empty field;
  Escape closes, then clears; a clear button takes clicks but no focus.
  The popup sits space-1 below the input as wide as the field's row, with
  no padding and the overlay shadow. Rows are a line of base text and,
  when the options have details, a muted line of small text; eight show,
  then the list scrolls, and a polite status counts them. Escape is taken
  only when it closes the popup or clears, and otherwise passes on. Enter
  on a closed popup keeps the focus, and `show_output` reports it as
  `ComboboxOutput::submitted`.
- `molecules::Breadcrumb`: Armature's breadcrumb, as its contract section
  sets it. A navigation landmark named "Breadcrumb" with a list of the
  pages: links to the pages above the current one, in Tab order, and the
  current page as plain words marked current. A muted chevron, hidden from
  assistive technology, follows each page but the current one. The trail
  wraps between items and within a long item, and `show` returns the page
  followed. A link is the target size tall but only as wide as its words.
- `InputType::DateTime`: a date and time, a browser's `datetime-local`,
  edited in parts as a date and a time are: year, month and day, then hours
  and minutes, with a comma and space between the date and the time. A part
  wraps without carrying, and the value drops zero seconds.
- `organisms::Calendar` and `CalendarWords`: Armature's calendar, as its
  contract section sets it. The application owns the month shown and the
  chosen day; the month buttons and the grid are three Tab stops; the
  arrows, Home, End, Page Up and Page Down (with Shift, a year) move the
  focus, keeping to the months of `min` and `max`; Enter, Space or a click
  chooses an enabled day. Today has a ring, the selected day the accent
  fill, a disabled day a line through it. A month button is disabled, still
  a Tab stop, in the month of its bound.
- `organisms::DatePicker`: Armature's date picker, as its contract section
  sets it. A date field whose calendar button opens the calendar in a dialog
  below the input, with the focus on the input's date or today, held within
  the bounds. Tab wraps inside the dialog; choosing a day fills the field,
  reports a change and returns the focus to the button; Escape or a click
  outside closes it without a change.
- `icons::Icon::Calendar`, Lucide's `calendar`, as Armature draws it.
- A held-disabled button, as pagination's and the calendar's boundary
  buttons, shows the not-allowed cursor.
- `dates`: `Date`, `Month` and `Weekday`, with the calendar arithmetic a
  calendar needs, written here with no date dependency. `dates::today` is
  the date components mark as today: the date `dates::set_today` gave, or
  else the local date, read through the new `jiff` dependency (default
  features off; `std`, `tz-system` and `tzdb-zoneinfo`), as a browser
  marks the local today. An empty year in a date `Input`
  with no `min` or `max` steps to today's year.
- `Input::min`, `Input::max` and `Input::step`, and the same on `Field`, as
  HTML's. Up and Down on a number step from the minimum, or zero, and stay
  within the bounds; a number outside them steps only toward them, as
  Armature's contract sets. A number, date or time out of range is reported invalid
  to assistive technology, with no error border, as Armature styles only
  `aria-invalid`. `InputType::out_of_range` makes the same check for the
  application's own error.
- `atoms::MultiSelect`, Armature's `select` with `multiple`: a
  multi-selectable list box with the WAI-ARIA recommended selection model.
  Up, Down, Home and End move the focus, Space and a click choose or
  unchoose, and Shift with Up or Down moves and chooses.
  `molecules::MultiSelectField` gives it a label, hint and error.
- `molecules::SelectField`, Armature's `field` of type `select`: a `Select`
  named by its visible label and described by its hint and error.
  `Field::input_type` and `Field::textarea` give a field the input's types
  and the `textarea` type. `atoms::Select::invalid` draws the error border
  and reports the select invalid.
- `atoms::InputType` and `Input::input_type`: the text, password, email,
  url, tel, search, number, date and time types of Armature's `input`. The
  type sets the role assistive technology reports. Up and Down add and take
  away one in a focused number input that holds a number.
- `molecules::TableToolbar`, Armature's `table_toolbar`: a named search with
  a clear button, a polite result count and trailing actions, returning a
  `TableToolbarIntent`. `organisms::Inspector`, Armature's `inspector`: a
  complementary landmark named by its level 2 heading, which takes the focus
  when asked. The inspector templates are drawn with both; they were private
  to the templates.
- `icons::Glyph`, a base-set `Icon` or the application's own glyph as SVG
  markup (`Glyph::Svg`), Armature's consumer inline SVG icon. `atoms::icon`,
  `Button::icon`, `Button::trailing_icon` and `IconButton::new` take either.
  The markup is drawn as the base set is: stroked `path`, `circle`, `line`
  and `rect` outlines in a 24 by 24 space.
- `foundations::tabular` gives a font with tabular figures, every digit one
  width, from "Barlow Tabular", which `install` adds: a copy of each Barlow
  weight whose digits are Barlow's `tnum` figures, because egui shapes no
  OpenType features. Fact values, numeric table cells, the pagination range,
  the inspector result count and progress value words use it, as Armature's
  `tabular-nums` does.
- `molecules::SwitchField`, Armature's `field` of type `switch`: a setting
  that applies at once, with Space and a click to turn it, its hint and
  error, and a dashed track when disabled.
- `molecules::RadioGroup` with `RadioOption`, Armature's `radio_group`: one
  Tab stop, arrow keys that move, check and wrap past disabled radios, and a
  hint and error that describe the group.
- `atoms::Progress`, Armature's `progress`: determinate with value words, or
  indeterminate with a moving segment.
- `atoms::Spinner`, Armature's `spinner`, and `Button::busy`, Armature's
  busy button: the application sets it, the button keeps its size and the
  focus, and Enter, Space and a click do nothing while it is busy.
- `atoms::disclosure` and `molecules::collapsible`, Armature's `disclosure`
  and `collapsible`: a full-width button with a chevron that shows or hides
  the content it controls.
- `foundations::reduced_motion`, `DURATION_LOOP` and `CHEVRON_SIZE`.
- `AppShell::focus_heading` moves the focus to the page heading in this
  frame, as Armature's `heading_rest` does after the rail navigates. Ask for
  it in the frame after `chosen` changes the page.
- `SideNav::footnote_ui` draws the footnote, Armature's footnote slot, in the
  footnote's small muted type, in place of the words `footnote` takes.
- `actions` on `ListInspector` and `TableInspector`, Armature's toolbar
  `actions` slot: controls at the toolbar's trailing end, after the search
  and the count, that move to a line of their own when they do not fit.
- `molecules::result_notice`, Armature's notice with `result` set: an atomic
  live region, a polite status for most tones and an alert for an error. It
  takes its message as words, and the region is named by its title and
  message, because AccessKit's platform adapters announce a live region's
  name, not the text inside it.
- The inspector templates start with a skip link to the details region,
  "Skip to " and the inspector title by default, shown only while it has the
  focus. Enter on it focuses the details region, now a complementary landmark
  named by its heading, and Tab goes on into the details. `skip_label` on
  `ListInspector` and `TableInspector` sets its words.
- `Select::groups` with `OptionGroup`, Armature's `optgroup`: named runs of
  options, each a group in the open list. `Select::fill` takes the width the
  layout gives. `Select::submits` makes Enter on the closed select submit it,
  as Enter submits a native select's form; `Select::show_output` returns
  `SelectOutput` with the choice and the submission.
- Targets grow to 44 points under a coarse pointer or in a viewport at most
  640 points wide, as Armature's `(pointer: coarse), (max-width: 40rem)` query
  grows them: buttons, inputs, selects, links, checkboxes, theme choices,
  menu items, tabs, sort headings, the search field and its clear button, and
  a selectable row's label. egui has no pointer type, so a touch event makes
  the pointer coarse. `foundations::target_size`, `control_height`,
  `compact_control`, `coarse_pointer` and `enlarged_targets` give the sizes
  for your own controls.
- The `AppShell` template, Armature's `app_shell`: a skip link to the page
  heading, the side navigation as a rail, the top bar, and a main landmark
  named by the page heading. The rail narrows under 800 points and becomes a
  row of links above the page under 520. The content area is a nav layout.
  `ShellPart` tells the application which part to draw.
- The `GroupedNav` organism, Armature's `grouped_nav`: captioned groups of
  links in a navigation landmark, with `NavGroup` for each group and
  `Destination` for the link chosen. Inside a nav layout narrower than 760
  points the links give way to a labelled select of the destinations, in
  their groups, with a Go button. Changing the select never navigates; Go, or
  Enter on the closed select, does, and the focus stays where it was.
- `layouts::nav_layout`, Armature's `armature-nav-layout` container: the
  region whose width decides between a grouped navigation's links and its
  picker.
- The `top_bar` organism, Armature's `top_bar`: a banner landmark named by
  its context, which it shows in small muted words, with the page's actions
  at the trailing end. The actions move under the context when they do not
  fit beside it.
- `foundations::SPACE_TOP_BAR`.
- The `SideNav` organism, Armature's `side_nav`: a navigation landmark of
  links on the rail's dark surface, named "Main" unless labelled. It marks the
  application's current page as the current link and reports the link a
  person chooses with a click or Enter. An optional brand has a mark, a title
  that can link home, and a subtitle; a caption and a footnote are optional.
- `foundations::SPACE_SHELL`, the gutter between the page and the window's
  edges, which dialogs and toasts already kept.
- `foundations::TEXT_BRAND`, `TRACKING_BRAND`, `BRAND_MARK_SIZE`,
  `TARGET_ENHANCED`, `SPACE_NAV`, `SPACE_RAIL_GAP` and `PRESS_OFFSET`.
- The rail colours for the side navigation, in both palettes: `rail_surface`,
  `rail_text`, `rail_muted`, `rail_divider`, `rail_current_surface`,
  `rail_current_text`, `rail_focus` and `rail_current_focus`. The rail keeps
  the same colours in the dark theme, and the contrast check holds its text
  and focus colours to the rail surfaces.
- The `Toolbar` molecule, Armature's `toolbar`: the WAI-ARIA Toolbar
  pattern. Its groups, named or not, are divided by separators, in a
  wrapping row or vertically. It is one Tab stop, on the control last
  focused; the arrow keys move between enabled controls and wrap, Home and
  End go to the ends, and a control added with `add_field` keeps its own
  keys.
- In a layout that justifies across, a `Button` with words fills the width,
  as a vertical toolbar's buttons do; an icon-only button keeps its size.
- The `layouts` module, Armature's layouts: `stack`, `cluster`, `grid` and
  `split`. They arrange children with the 16 point gap and add nothing
  else. A grid fits as many 192 point columns as the width holds, one below
  520 points; a split stacks its two regions when two 192 point regions no
  longer fit side by side.
- The `Tabs` organism and `Tab` atom, Armature's `tabs` and `tab`: the
  WAI-ARIA Tabs pattern with manual activation. The tab list is one Tab
  stop, on the selected tab; the arrow keys move the focus and wrap, Home
  and End go to the ends, and Enter or Space selects. Only the selected
  tab's panel is drawn, and the panel takes the focus itself. The tabs sit
  in a row on a line, or with `vertical` at the panel's leading edge. Their
  focus ring is square, as a browser's outline is around a square tab.
- The `Sheet` organism, Armature's `sheet`: a dialog the full height of the
  window at its trailing edge, 480 points wide, with a dialog's title bar,
  contents and actions. The title bar stays put while the contents scroll.
  A modal sheet dims the page and behaves as `Dialog`. `.modal(false)`
  leaves the page usable: opening does not move the focus, Tab does not
  wrap, Escape closes it while the focus is in it, and closing returns the
  focus only if it was in the sheet.
- The `Dialog` organism, Armature's `dialog`: a modal WAI-ARIA dialog named
  by its title, with a title bar holding the title and a Close icon button,
  the caller's contents, and with `show_with_actions` the buttons that
  finish the task at the trailing edge. It shares the confirm dialog's
  focus handling: the focus moves in on opening (to `initial_focus`, else
  the first control after the title bar, else Close), wraps inside, and
  returns to the opener or `return_focus` on closing. Escape and Close set
  `DialogResponse::close`.

- The `ToastGroup` organism, Armature's `toast_group`: at most one toast of
  each kind (error, warning, success, info) and a connection toast, stacked
  at the top trailing corner, or across the width in a narrow window. Errors
  and the connection toast sit in an assertive alert region, the others in a
  polite status region, both always present. A toast never takes the focus;
  its "Dismiss" icon button returns the focus to where it was before. An
  error stays until dismissed; the others leave after 8 seconds of egui's
  input time, paused while hovered or focused. A new message restarts its
  kind's time.

- The `CheckboxField` molecule, Armature's `field` of type `checkbox`: a
  dual-state checkbox before its label in one row at least the target size
  tall, with the field's hint and error beneath. A click on the row or Space
  checks or unchecks it; Enter does not. It is named by its label,
  described by its hint and error, and invalid while it has an error.

- The `ConfirmDialog` molecule, Armature's `confirm_dialog`: a modal WAI-ARIA
  alert dialog named by its title and described by the caller's
  explanation. Cancel ("Cancel" unless renamed) comes before Confirm and
  takes the focus on opening; Tab and Shift+Tab wrap between them; Escape
  cancels; the page behind takes no input. On closing, the focus returns to
  the widget that opened it, or to the caller's `return_focus` when that
  widget is gone. `show` returns a `ConfirmIntent`. The gallery shows it
  with a row menu's "Remove…", as Armature's catalogue does.

- The `MenuItem` atom and the `ActionMenu` organism, Armature's
  `menu_item` and `action_menu`: the WAI-ARIA Menu Button pattern. The
  trigger is an ellipsis icon button named by its label, or a secondary
  button with words and a chevron. The menu opens below the trigger, or
  above it and at its end edge when there is no room, in optional named
  groups divided by separators. Items take the error tone; a disabled item
  stays focusable and does nothing. `show` returns the index of the item
  activated, after the focus is back on the trigger.

- The `IconButton` molecule, Armature's `icon_button`: a square icon-only
  button named in words, shown as its hover text, in either variant.
  `.pressed(bool)` makes it a toggle that reports its pressed state and shows
  the selected surface with a marker bar along its lower edge.

- The `Button` widget behind `atoms::button`: `Button::new(label)` with
  `.variant`, `.tone(Tone::Error)` for a destructive action, and `.icon` and
  `.trailing_icon` for a glyph before or after the words. A button is 33.5
  points tall, as in Armature, and its hover mixes 5% ink into its fill.

- `UX-CONTRACT.md` and the shared block in `AGENTS.md`, replicated byte for
  byte from Armature, and the `ux-contract` gate (`scripts/check-ux-contract`)
  that fails when they drift from Armature's `main`.

- The `icon` atom and the `icons::Icon` set: Armature's 33 Lucide glyphs,
  vendored under the ISC licence and drawn as vectors with round caps at 16
  points, hidden from assistive technology. The search, clear and sort
  glyphs of the templates and the data table now come from the set.

- The `label`, `Input` and `Select` atoms. `Input` is Armature's `input`
  (and, with `Input::multiline`, its `textarea`): one control tall, named by a
  visible label or an accessible name, with a placeholder, password mode, a
  double-weight invalid boundary and Armature's dashed disabled treatment.
  `Select` is the select-only combobox `pagination` already used, now public,
  with Armature's 16-point chevron inset and an accent boundary on hover.
  `Field` draws its control with `Input`, at Armature's 13-point control text.

- The `link` atom (accent, underlined, a 24-point target; Enter follows it,
  Space does not), the `facts` molecule (a description list of small muted
  labels and emphasised values), the `record_header` molecule (a level 2
  title, context, a status badge, trailing actions and a divider) and the
  `panel` organism (a paper region named by its level 2 heading, with
  trailing actions). The gallery's details use the header and facts.

- The `status` atom, Armature's status badge: short words in an 11-point
  emphasised chip with a line border, tinted by tone (ink on canvas, or a
  tone's emphasis colour on its surface). It is a label, not a Tab stop. The
  `SPACE_HALF` and `RADIUS_SMALL` tokens give its insets and corners.
  `PARITY.md` lists every Armature component and the state of its egui
  counterpart.

- Armature's light and dark palettes as a typed `Palette`, with Armature's
  token role names, its spacing, shape, control and type measurements, and a
  `contrast_failures` check against Armature's contrast contract.
  `foundations::install` gives each of egui's appearances an Armature style
  and installs Barlow at weights 400 and 600 (SIL Open Font License 1.1);
  `foundations::emphasis` gives the 600 weight for your own text.

- The `button` and `eyebrow` atoms, and the `page_heading`, `Field`,
  `notice`, `theme_switch`, `ListRow` and `empty_state` molecules, extracted
  from the cmx-gui and intent-graph prototypes and aligned with Armature's
  Phoenix components. `page_heading` has a title exposed as a level 1
  heading, an optional eyebrow and description, and actions. `empty_state`
  has a title in emphasised words (not a heading), an explanation and any
  number of actions, centred, with no surface of its own. `Field` keeps a
  visible label, a persistent hint, a placeholder and a visible error, and
  reports itself invalid. `ListRow` matches Armature's `list_row`: a single-select
  listbox option, at least 44 points tall with its divider and growing with
  wrapped text (61 with a second line), a 13-point emphasised label, an
  11-point muted second line, an accent bar when selected, and a focus ring
  inside the row that covers the bar.

- The `ListInspector` template, in visual and behavioural parity with
  Armature's `list_inspector`: a paper panel; a toolbar with an icon search
  named "Search records", an inline clear button and a grouped result count;
  a named list box of `ListRow` options that is one Tab stop, with Up, Down,
  Home and End moving the focus and the selection; a "Record details" region beside or below the
  list; plain empty words when there are no records; and an empty state when a
  search finds nothing. Both clear actions return the focus to the search. The
  result count and the selection status ("No record selected.") are polite
  live regions. It returns intents; the application owns the records, query,
  filtering and selection.

- The `pagination` molecule, matching Armature's `pagination`: a polite
  range status ("26–50 of 2,000"), a "Records per page" select, and Previous
  and Next buttons, in a navigation group named "Table pages". It returns a
  `PaginationIntent`. Its select follows the WAI-ARIA select-only combobox
  pattern, with the focus kept on the select while its options are open.

- Full keyboard behaviour as the norm: each interactive component follows its
  WAI-ARIA Authoring Practices pattern, documented in the README's Keyboard
  table and tested key by key. `theme_switch` is one Tab stop, on the checked
  choice, and all four arrow keys move it, wrapping at the ends. A button in a
  disabled `Ui` takes Armature's disabled treatment (canvas surface, muted
  words, dashed boundary) and is not a Tab stop.

- The `DataTable` organism, matching Armature's `data_table`: columns that
  can be numeric, sortable or the row label; sort headings with sort icons and
  directions; selectable, striped rows in two densities; empty words or empty
  content. A table that sorts or selects is a keyboard grid and one Tab stop,
  with arrow, Home, End and Ctrl+Home/End movement through the header row and
  body, selection following Up and Down, and single-control cells focusing
  their control. A plain table's scroll region is a Tab stop that the arrow
  keys scroll.

- The `TableInspector` template, matching Armature's `table_inspector`: the
  list inspector's panel, toolbar, no-results state and details region around
  a selectable `DataTable` and `pagination`.

- A page button that becomes disabled while it has the focus keeps it.

- A gallery example and egui_kittest tests across the accessibility tree.
  `ARMATURE_GALLERY_BACKGROUND=1` opens the gallery without taking the
  focus.

### Fixed

- A dialog, sheet or confirm dialog is the only dialog assistive
  technology meets. egui gave the modal layer around it a dialog node of its
  own, with no name and no place on screen; that layer is now a plain
  container.
- The list and table inspectors' hidden selection status has a one-point
  place on screen, as the web's visually hidden text has, where it had none.
- A test walks the whole gallery's accessibility tree, and others the open
  menu, dialogs, sheets, tabs, toasts, select, combobox, date picker,
  toolbar and app shell, and fail on any node without finite bounds with a
  size.

- The toast stack's alert and status regions are named by the words their
  toasts show, so macOS announces a toast when it arrives. They had no name,
  and AccessKit's macOS adapter announces nothing for a live region without
  one.
- Groups, radio groups, regions, landmarks and table rows have bounds in the
  accessibility tree, as do table headings and cells that cannot take the
  focus. egui writes bounds only for focusable widgets, so these had none,
  and macOS reported empty frames for them.
- Each data table heading and cell is a child of its row in the
  accessibility tree. A heading or cell that could not take the focus hung
  from the root of the tree, so macOS showed it outside the table.

[Unreleased]: https://github.com/svetzal/armature-egui/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/svetzal/armature-egui/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/svetzal/armature-egui/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/svetzal/armature-egui/releases/tag/v0.1.0
