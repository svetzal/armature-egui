# Parity with Armature

This file is the release checklist for parity. It lists every component in
Armature's registry (`Armature.UI.Registry`) with the state of its egui
counterpart. Update it in the same commit as the component.

Armature reference: the `main` branch of the Armature repository. The shared
behaviour, keys and words are in `UX-CONTRACT.md`.

## States

- **Built**: the egui component has Armature's roles, keys and appearance.
- **Built, gaps**: it exists, and the gaps column says what is different.
- **Missing**: there is no egui counterpart yet.
- **Web only**: it does a job egui does another way; the reason column says
  which way. It does not block a release.

Usage counts are component calls in Bedrock, Roost and the system template.
They set the build order of the missing components.

## Atoms

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `eyebrow` | `atoms::eyebrow` | Built | |
| `button` | `atoms::button`, `atoms::Button` | Built | |
| `link` | `atoms::link` | Built | |
| `icon` | `atoms::icon`, `icons::Icon`, `icons::Glyph` | Built | The consumer's inline SVG is `Glyph::Svg`, drawn as the base set is: stroked `path`, `circle`, `line` and `rect` outlines in 24 by 24. Fills and other elements, which a browser would render, are not drawn (README, known gaps). |
| `input` | `atoms::Input` | Built, gaps | Placeholder text is muted, as the contract's "Text field and textarea" sets; egui's own hint colour is its weak text, so the input sets that to muted. `InputType` gives the text, password, email, url, tel, search, number, date, time and date-and-time (`datetime-local`, `InputType::DateTime`) types their roles; Contract: "Number, date and time fields". `min`, `max` and `step` bound Up and Down on a number, and a number outside its bounds steps only toward them. A number, date or time out of range is reported invalid to assistive technology with no error border. A date or time is edited in parts: Tab moves between them, and Up and Down change the focused part and wrap, the year within the years of `min` and `max`, as the contract sets. A date and time has the date's parts, then the time's, with the comma and space the contract gives for en-CA between them, and its value drops zero seconds. Typing, clearing, empty parts (an input with every part empty is muted, like a placeholder; once any part has a value, every part is ink), the day's 1 to 31 wrap and when seconds show follow the contract. Side-by-side, headless, light and dark, against the catalogue's "Meeting" and "Follow-up" date-and-time inputs: the same 235 by 36 box and words, but for the AM/PM part. Locale gap: the parts are always in the en-CA order (year, month, day) on a 24-hour clock, where a browser follows the locale, and a 12-hour locale, en-CA among them (the contract's "2028-03-15, 10:30 AM"), adds an AM/PM part, which egui does not have. A date with a calendar to choose from is `organisms::DatePicker`; a plain date, time or date-and-time input has no picker button and no Tab stop beyond its parts, as the contract sets. A time or date and time with no seconds counts as :00 against `min` and `max`. A checkbox is `molecules::CheckboxField`. |
| `select` | `atoms::Select`, `atoms::MultiSelect` | Built | `multiple` is `MultiSelect`, a list box with the WAI-ARIA recommended selection model and Armature's tokens, where a browser draws its own list box with the platform's keys. |
| `textarea` | `atoms::Input::multiline` | Built | Placeholder text is muted, as for `input`. |
| `menu_item` | `atoms::MenuItem` | Built | |
| `tab` | `atoms::Tab` | Built | |
| `label` | `atoms::label` | Built | `visually_hidden` is `accessible_name` on the control. |
| `status` | `atoms::status` | Built | |
| `timestamp` | `atoms::Timestamp`, `TimestampFormat`, `TimestampWords` | Built, gaps | Contract: "Timestamp". A moment is a `SystemTime`, a day a `dates::Date`, and `Timestamp::parse` reads ISO 8601 text: with an offset it shifts to UTC, without one it is taken as UTC, a date alone is a day, empty text is missing, and other words show as recorded. The forms, the relative words, their whole units, the exact moment in muted words in parentheses beside them, the label, the missing words (muted, with no label), the own words and every word as a parameter (`TimestampWords`) follow the contract. The application gives `now` to `relative`; the words keep counting from it by egui's input time, and the timestamp asks egui for a frame just after the next whole unit passes, so they change within a second with no redraw from the application. A relative day shows its date, and own words replace relative words, where Phoenix raises an error for both. It takes egui's body size and text colour, the nearest thing to the words around it, with tabular figures. A moment is one `Time` node named by all its words, the label among them; missing and recorded words are a `Label`. Never live, never focusable. Side-by-side, headless, light against the catalogue's example: the same words, colours and tabular figures. Gap: AccessKit has no machine-readable value for a time, so the exact ISO 8601 moment Phoenix puts in `datetime` reaches no assistive technology; the words carry the moment. Phoenix's label is outside its `time` element, and here it is in the same node. |
| `calendar_day` | inside `organisms::Calendar` | Built | Contract: "Calendar". A day is drawn by the calendar, not offered on its own: egui has no use for a lone day cell. |

## Layouts

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `stack` | `layouts::stack` | Built | |
| `cluster` | `layouts::cluster` | Built | |
| `grid` | `layouts::grid` | Built | |
| `split` | `layouts::split` | Built | |

## Molecules

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `page_heading` | `molecules::page_heading` | Built | |
| `step_list` | `molecules::StepList`, `StepListState`, `StepListStatus`, `StepListSteps`, `StepListWords` | Built | Contract: "Step list". The application owns each step's state and adds the steps in order; a step's detail is drawn by the application's closure, in small muted words unless it says otherwise, indented to the title. The list is a `List` named by its label, each step a `ListItem` reading its number (a `Label`, when `numbered`), its title, its state words, then its detail. The current step, the first `Current` one or else the first `Running` one, has `AriaCurrent::Step`, set once every step is drawn. A running step's words are a polite `Status`; every other state's words are a `Label`. Rows, the number column, the emphasised current title, the state's icon space and colours, and the words follow the contract; `Trace` draws its steps with the same private row, and keeps a state and the list's words on every step. A step's state is `impl Into<Option<StepListStatus>>`: a `StepListState`, a state in the step's own words through `StepListState::in_words`, which replace only the words (the icon, emphasis, colour, current step and polite status stay the state's), or `None`, an ordered stage with no state words, no icon, no room kept for them, that is never current. Words without a state cannot be written, so the contract's error is a compile error, not a runtime one. Side-by-side, headless, light against the catalogue's numbered launch and its flow: the rows (24 points, 42 with a detail), the number column, the icons, the state words and the emphasised current step match; only text antialiasing differs. Against the catalogue's site checks and stages with no state, the own words, their alignment with the list's words, the error emphasis and the stages' full-width titles match. |
| `identifier` | `molecules::Identifier`, `IdentifierWords` | Built, gaps | Contract: "Identifier". The value is a `Code` node named by the value, in egui's monospace face at egui's body size and text colour, the nearest thing to the words around it, and breaks anywhere, so it never widens its container. Without copy it takes no focus. `copy(label)` adds the copy button, `molecules::IconButton` with the copy icon, named "Copy commit SHA" and so on; Enter, Space or a click copy, and the focus stays. The value, button and words are centred on one another in a row as tall as the tallest, and the value wraps beside the button. The outcome words are a polite, atomic `Status` node, in place and empty before the first copy, small muted "Copied" or the failure words in the error emphasis, cleared 4 seconds later by egui's input time or replaced by the next copy; a redraw keeps them. Side-by-side, headless, light against the catalogue's example: the record ID in a sentence, the commit SHA with "Copied" and the address wrapping beside its button in a 240-point column match, but that the browser prefers to break the address after a hyphen and egui breaks it at the column's edge. Gaps: egui's `Context::copy_text` reports no outcome, so a plain `ui.add` always says "Copied"; an application whose clipboard can refuse writes through `show_with_clipboard`, which returns the failure words. egui has no way to select a label's text from code (`LabelSelectionState` has no setter), so a failed copy does not select the value; the value is selectable text a person can select by hand. |
| `segmented_control` | | Missing | Pending. See `segmented_control` in the shared contract for text choices and keyboard behaviour. |
| `theme_switch` | `molecules::theme_switch` | Built | |
| `field` | `molecules::Field`, `molecules::SelectField` | Built, gaps | `Field` takes the input's types through `input_type` and is a text area with `textarea`; `SelectField` is the select type, and a prompt is its first option; `MultiSelectField` is the select type with `multiple`. `CheckboxField` and `SwitchField` are the checkbox and switch types. `Field` passes `min`, `max` and `step` to its input. The gaps are the input's: the en-CA part order, and no browser picker on a date or time; a date field with a calendar is `organisms::DatePicker`. |
| `notice` | `molecules::notice`, `molecules::result_notice`, `molecules::NoticeWords` | Built | Contract: "Notice". `result_notice` is the notice with `result` set. A success, warning or error notice shows circle-check, triangle-alert or circle-alert at 16 points in the tone's emphasis colour, centred on the first 19.5-point line, with the title and content `space-2` after it; a neutral notice has no icon, and its content starts where the icon would be. Each toned notice starts with a `Label` node saying "Success", "Warning" or "Error", one point square with no ink, ahead of the title and content, and a result's live region is named by those words, the title and the message. `notice_with_words` and `result_notice_with_words` take the tone words in another language. The palette's contrast check holds the success and warning emphasis at 3:1 on paper and canvas, as Armature's token table does. Side-by-side, headless, light and dark against the catalogue's "notice in use": the icons, their colours and places, the 24-point indent of the words and the notice heights match. |
| `confirm_dialog` | `molecules::ConfirmDialog` | Built | |
| `empty_state` | `molecules::empty_state` | Built | Contract: "Empty state". Actions are added through `EmptyStateActions::add`, so the row can place and wrap them. The title is optional: `title` takes a `&str` or `None`. After a title the explanation is muted; alone it is the one message, in ink. Neither is a heading. |
| `list_row` | `molecules::ListRow` | Built | |
| `facts` | `molecules::facts` | Built | Values have tabular figures from `foundations::tabular`. |
| `table_frame` | `molecules::TableFrame` | Built | Named scroll region, native table roles and Tab order. Compared in both themes with the simple and editable Phoenix tables. Unstriped rows inherit the host surface. |
| `table_heading` | `molecules::TableHeading` | Built | Shares `Column` with the grid. Independent sort buttons and direction on the sorted heading. |
| `table_detail` | `molecules::TableDetail` | Built | Multiple open forms with stable keys and a spanning cell pinned to the visible width. A closed row has no controls or content. The disclosure names the target while open. |
| `table_toolbar` | `molecules::TableToolbar` | Built | Optional delay, placeholder and UTF-16 length limit. The `actions` slot is `show_with_actions`. The application owns the query; `show` returns a `TableToolbarIntent`. The inspector templates draw it. |
| `icon_button` | `molecules::IconButton` | Built | Takes a base-set `Icon` or the consumer's `Glyph::Svg`. |
| `toolbar` | `molecules::Toolbar` | Built | Controls are added through `ToolbarGroup::add`, and `add_field` for one that keeps its own keys, so the toolbar knows them. |
| `pagination` | `molecules::pagination` | Built | Tabular figures from `foundations::tabular`. |
| `breadcrumb` | `molecules::Breadcrumb` | Built, gaps | Contract: "Breadcrumb". `show` returns the index of the page followed. The current page is a `Label` node with `aria-current` page; AccessKit keeps a label's words in its value. The chevrons are painted with no node. Gap: egui has no right-to-left page direction, so the chevron never flips. A muted chevron follows each page but the current one, inside its item, as Armature's list item holds it, so a wrapped line ends with its chevron; an item whose words wrap takes the whole line. Wrapped lines are 1.5 lines apart. A link keeps the target height but only its words' width on every pointer, so the gaps between items are even, as the contract now sets. Side-by-side, headless, light and dark, at 1280 and 360 wide against the catalogue's five-page trail and one-page trail: the item widths match to the pixel at 1280 (56, 95, 323, 70, 63). The space a link's words wrap at is not underlined, as in the browser. |
| `combobox` | `organisms::ComboboxField`, `ComboboxOption` | Built, gaps | Contract: "Combobox field". The application's filter is a closure from the typed words to options, run each frame while the input has the focus; when its options change, no option is in visual focus. The value is `chosen`, an option the application owns and can set; the response is changed only when the choice changes. Keys, leaving, clearing, "No matches", the polite count, eight options then a scroll, and the option's muted detail follow the contract. The clear button takes clicks but is not a Tab stop. AccessKit reports the focus on the input's active descendant while it has one, as a browser does. Enter on a closed popup keeps the focus, as in a browser, and `show_output` reports it as `submitted`, where a browser submits the form. Gap: the status announces when its words change, so new options with the same count are not announced again. A row is one line of base text, two with a small detail line when the options have details, with space-1 above and below and never under the target size; the popup has no padding, sits space-1 below the input as wide as the field's row (the input and the clear button), and casts the overlay shadow. Escape is consumed only when it closes the popup or clears; otherwise it passes on, and `organisms::Dialog` and `Sheet` read Escape after their contents, so an enclosing dialog closes only then. Side-by-side, headless, light and dark, against the catalogue's "Customer" example (twelve customers with emails, "a" typed and the second option in visual focus, then "zz"): the 698 by 36 input, the 738-wide popup, 47-point rows, eight rows then a scroll, and the 29-point "No matches" row match. |
| `record_header` | `molecules::record_header` | Built | |

## Organisms

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `side_nav` | `organisms::SideNav` | Built | `footnote` takes words and `footnote_ui` draws the footnote slot. The narrow rail and the row layout are drawn only inside `templates::AppShell`, which measures the shell as Armature's container query does. |
| `top_bar` | `organisms::top_bar` | Built | |
| `grouped_nav` | `organisms::GroupedNav` | Built | The picker shows inside a `layouts::nav_layout` narrower than 760 points, as inside Armature's `armature-nav-layout` container. |
| `panel` | `organisms::panel` | Built | |
| `action_menu` | `organisms::ActionMenu` | Built | |
| `data_table` | `organisms::DataTable` | Built | Headings stay in view while the rows scroll, and scroll with them while the focus is in the table, as Armature's `:focus-within` rule does. Contract: "Rows given a few at a time" is Web only, with no egui counterpart: Phoenix takes changed rows through a LiveView stream so the server need not send the whole list to the browser each time. egui draws each frame from the application's own data in the same process: `DataTable::show` takes only the rows' keys, and the cell closure reads each cell from the application, so there is nothing to send and no list to keep in step. As in Phoenix, the table never counts its rows; the count and the pages are the application's. |
| `calendar` | `organisms::Calendar` | Built | Contract: "Calendar". The application owns the month (`dates::Month`) and the selected day (`dates::Date`); today comes from `dates::today`, the local date unless `dates::set_today` gives one, where Phoenix takes `today` as an attribute. The words are `CalendarWords`, Monday first as Armature's. A day out of the Tab order still takes the focus from assistive technology, as a browser's `tabindex="-1"` does. Headless side-by-side, light and dark: the same 224 by 218 size, cells, today ring, selected fill, disabled line, adjacent-month days, focus ring and disabled month button. The heading matches too, at 14 points, since Armature main scoped the panel's heading rule to the panel's own heading. |
| `date_picker` | `organisms::DatePicker` | Built | Contract: "Date picker". The field's value is the `YYYY-MM-DD` string a date input edits, and `min` and `max` are `dates::Date`s that bound both the input and the calendar. The response is the input's, changed when a day is chosen, as a form sees a typed date. The dialog is an egui foreground area below the input. It takes Escape for itself, and it does not set egui's modal layer, so a click outside reaches what it lands on, as a light-dismiss popover's does. Headless side-by-side, light and dark, closed and open with the focus on today: the same row (a 698-wide input, then a 32 by 32 button 8 to its right), the same 250 by 244 dialog 4 below the input at its start, and the same calendar inside. The input is 36 tall in both, the control height. Both mute the empty `yyyy-mm-dd`, as the contract's rule for empty parts sets. |
| `inspector` | `organisms::Inspector` | Built | Link-to-its-id becomes `Inspector::focus`, which the templates' skip link uses. |

## Templates

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `app_shell` | `templates::AppShell` | Built | The top actions, heading actions and content slots are one closure told which `ShellPart` to draw, an API shape the contract leaves to each side. The footnote slot is `SideNav::footnote_ui`. `focus_heading` is the counterpart of `heading_rest`: the application asks for it in the frame after the rail changes the page. |
| `table_inspector` | `templates::TableInspector` | Built | Accepts the toolbar search options. The toolbar's `actions` slot is `actions`. Taking its rows through a LiveView stream is Web only, for the reason in `data_table`'s row. |
| `list_inspector` | `templates::ListInspector` | Built | Accepts the toolbar search options. |

## New in both libraries

Stacey chose these components for both libraries. Armature writes each one's
section of `UX-CONTRACT.md` as it builds it; the egui version follows that
section, in this order. Each row moves to its tier's table once Armature's
registry lists it.

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `field` type `checkbox` | `molecules::CheckboxField` | Built | Contract: "Checkbox field". The application owns the `bool`; there is no form submission, so no "true" or "false" values. |
| `toast_group` | `organisms::ToastGroup` | Built | The Phoenix flash becomes one application-owned message per kind; `show` returns the kind to clear. Its 8 seconds count egui's input time. Each toast is a notice, so an error, warning or success toast, and the connection toast, show the tone icon and start with the tone words, which `tone_words` translates; the live regions' names carry them. |
| `dialog` | `organisms::Dialog` | Built | The actions slot is `show_with_actions`. |
| `sheet` | `organisms::Sheet` | Built | `.modal(false)` for the non-modal sheet. |
| `tabs` | `organisms::Tabs` | Built | The panel takes the selected index; the caller selects on `chosen`. |
| `field` type `switch` | `molecules::SwitchField` | Built | Contract: "Switch field". The application owns the `bool` and applies it on `changed`; there is no form submission, so no "true" or "false" values. |
| `field` type `range` | `molecules::SliderField` | Built, gaps | Contract: "Slider field". The application owns the value, an `f64`, and applies it on `changed`, which is reported for each change, as the hook's input events are; there is no form submission. `range` and `step` default to 0, 100 and 1, and a maximum below the minimum or a step not above zero are taken as a browser takes them. A value outside the range or between steps is shown on the nearest step, as Phoenix renders it, without changing the application's value. The value words drop a whole number's point and trailing zeros, as the input's value does. The slider is a horizontal `Slider` node with its value, bounds, step and value text, and takes AccessKit's set value, increment and decrement as well as the keys; a key with a modifier does nothing, as in the hook. The label is a `Label` node, no Tab stop, and a click on it focuses the slider, as a `label for` does. A press on the track focuses the slider, as a browser does. An invalid slider's border takes a point from each end of the thumb's travel, as the input's border box does. Gap: egui has no right-to-left page direction, so Left always decreases the value. Side-by-side, headless, light and dark, at 738 wide against the catalogue's sliders (Brightness at 40 with its hint, Search distance at 12 and at 50 km with its error, Volume disabled at 70; at rest, Brightness focused, and invalid): the label rows at 0, 95 and 164 (190 with the error), the controls 24 tall at 29, 124 and 193 (219), the 4-point track, the fill to the thumb's centre, the error border, the focus ring and the colours match; the thumb's edge differs by under a point of antialiasing, as Chromium puts the native thumb on a whole pixel. |
| `radio_group` | `molecules::RadioGroup`, `molecules::RadioOption`, `molecules::RadioLayout` | Built | Contract: "Radio group". The application owns the checked index, `None` for none. `RadioOption::description` puts one small muted line under the label, aligned with it, and is the radio's AccessKit description. `RadioLayout::Cards` draws each option as a card: paper in a line border with panel corners and `space-3` padding, the hover surface under the pointer, the selected surface in the selected cue's border while checked, and the canvas with a dashed border and muted words while disabled; the radio is at the start of the label's line, a click anywhere on the card checks it, and the focus ring goes around the card. The cards fill the row in equal columns at least the layout min width (192), as many as fit and no more than there are cards, `space-2` apart, and each card in a row is as tall as the tallest, as a CSS grid row stretches them; narrower than two columns, they stack. The keys are the list's. A group without descriptions in the list layout draws as before. Side-by-side, headless, light against the catalogue's Plan cards and Reminders: the card sizes (82 tall), borders, surfaces, the radio's place and the description's line match; egui's panel is 6 points narrower than the catalogue's, so Enterprise's description wraps a word earlier. The circle is drawn in Armature's colours where a browser draws its own native radio, so the unchecked circle in the dark appearance is Armature's paper, not the browser's grey. |
| `progress` | `atoms::Progress` | Built | Reduced motion follows `foundations::reduced_motion`, because egui does not read the platform's setting (see the README's known gaps). The value words have tabular figures. |
| `meter` | `atoms::Meter` | Built | Contract: "Meter". The tone is HTML's meter algorithm as Phoenix ports it (thresholds held in the range, the optimum at the middle unless set), unit-tested with Phoenix's cases. A `Meter` node with its value, bounds and value words, no focus and no live region. The bar clips its full-height fill to its round ends, as the meter's overflow does. Side-by-side, headless, light and dark, at 738 wide against the catalogue's meters (Storage free at 40 and, after Use 8 GB four times, at 8 GB in the poor tone; Profile complete; Response time): the meters at 0, 101 and 152.5, each 35.5 tall with the 8-point bar 27.5 down, the full-height fill, its round start and cut end, and the colours match to the pixel; only the text's antialiasing differs. |
| `spinner`, `button` `busy` | `atoms::Spinner`, `atoms::Button::busy` | Built | The application sets `busy`; nothing makes a button busy by itself, as the contract says of LiveView. Reduced motion as for `progress`. |
| `disclosure` | `atoms::disclosure` | Built | The caller gives the content's `Id`, which the button controls while expanded. |
| `collapsible` | `molecules::collapsible` | Built | An accordion is collapsibles in a `Ui` with no vertical item spacing, where Armature's block layout stacks them flush. |
| `split` with a separator | `layouts::ResizableSplit`, `SplitOutput` | Built, gaps | Contract: "Split with a separator". The application owns the value, a `u8` percentage, and keeps `SplitOutput::settled`; the split reports after each key that moves the separator and when a drag ends, never during one, and nothing when the value does not change. Bounds are held between 0 and 100 and put in order, where Phoenix raises on bad ones. A drag follows the pointer between whole percentages and settles on the nearest on release; the separator's AccessKit value is a whole percentage throughout. A press and release without a move leaves the value and the focus as they were. The separator is a vertical `Splitter` node with its value, bounds and step, controlling the primary pane, a generic container as Phoenix's `div`. Each pane's widgets are keyed by the pane, so they keep their ids and focus as the separator moves. Below two `LAYOUT_MIN_WIDTH` and `SPACE_4` (400) the panes stack with no separator. Gaps: egui has no right-to-left page direction, so Right always makes the primary pane larger. Windows UI Automation reports a splitter's range value as read-only ([AccessKit #866](https://github.com/AccessKit/accesskit/issues/866)); the separator takes no value from assistive technology anyway, only keys. Side-by-side, headless, light and dark, at 738 wide against the catalogue's split at 40 (at rest, the separator focused by Tab, then hovered): the primary pane's 287.2 width, the secondary pane at 303.2, the line centred at 295.2, 1 point in line colour at rest and 3 in accent on hover, and the focus ring around the 24-point hit area match to the pixel. The split is 4 points shorter because egui's label line is 17 points where the browser's paragraph line is 21; that is the panes' content, not the split. |
| `tree_grid` | `organisms::TreeGrid`, `TreeGridOutput` | Built, gaps | Contract: "Treegrid". The caption is drawn above the headings, as the data table's is, unless `caption_hidden`. The rows are unstriped and at the data table's default density, as Armature's treegrid has neither attribute. The application owns the `TreeNode`s and the `TreeState`, as for the tree view, and draws the cells after the first, which holds the row's indent, chevron and words. Grid column 0 is the row itself: on a row the tree keys apply, in a cell the grid keys apply, and Left in the first cell returns to the row. Selection is single and never follows the focus; Enter and Space select. Sorting reports the heading's key in `TreeGridOutput::sort`, and the application orders the rows within each parent. Every row writes AccessKit's level, position, set size, selected and expanded states, and a busy row is described by "Loading", an empty expanded row by "Empty". The first cell is a row header. A click on a chevron gives the focus back to the row, cell or control that held it, as egui surrenders the focus on any click; the application's cells are keyed by their row, so a control keeps its focus when rows above it open or close. Gaps: egui has no right-to-left page direction, so the chevron never flips; macOS hears the treegrid as a table, with no level, position, set size or expanded state (see "Accessibility on macOS"). Side-by-side, headless, light and dark, at 726 wide against the catalogue's Project files (sorted by name, docs, archive busy and scratch empty expanded, README.md selected, then the focus on docs' first cell by key): the heading widths (353, 173, 200), the row tops and their 45-point height, scratch's 63, the toggle at 16 and the words at 36 and 52, and the caption's words 12 in and 14 down with the headings 45 below the caption's top, match to the pixel, as do the colours, the spinner, the selected bar and the focus ring. |
| `tree_view` | `organisms::TreeView`, `TreeNode`, `Children`, `TreeState`, `TreeOutput` | Built, gaps | Contract: "Tree view". The application owns the nodes and a `TreeState` of expanded and selected keys, which it keeps between frames. A parent's children are `Children::NotLoaded` until the application has them: expanding it reports its key in `TreeOutput::load`, and it is busy, described by "Loading", until the application gives `Children::Loaded`. The response is changed when the selection changes. Every node writes AccessKit's level, position and set size, which count from zero where ARIA's level and position count from one, and the set size is also on the tree and on each group, where AccessKit reads it. The "Empty" line under an empty parent is painted with no node, as the parent's description carries it. A click on a chevron expands or collapses and gives the focus back to the node that held it, as egui surrenders the focus on any click, except that collapsing a parent that holds the focus moves it there. Gaps: egui has no right-to-left page direction, so the chevron never flips; macOS hears no level, position, set size or expanded state (see "Accessibility on macOS"). Side-by-side, headless, light and dark, at 738 wide against the catalogue's Files tree (docs, archive busy and scratch empty expanded, README.md selected, then the focus on guides by key) and Regions tree (North America expanded, Canada and Mexico selected): rows full width at every level (738 from the tree's edge), row tops, the 29-point rows, the 26-point "Empty" line, the chevron column at 8 and 24 and the words at 28 and 44 match to the pixel, as do the colours, the busy spinner, and the selected surface, accent bar and focus ring, which start at the tree's edge. Re-shot after Armature made its rows full width, as Stacey decided on 2026-12-08. |
| `feed` | `organisms::Feed`, `FeedArticle`, `FeedEnd`, `FeedOutput` | Built, gaps | Contract: "Feed". The application owns the articles and says with `more` whether it has more at each end; the feed asks through `FeedOutput::load`, once until `loading` has been set and cleared, and the application sets `loading` to that end until the articles arrive. The focus reaching the first or last article asks, and so does a scroll that brings it into view; opening the feed and articles arriving or leaving are not scrolls, so a feed that opens or grows with an end in view asks for nothing. Page Down and Page Up, Ctrl+End and Ctrl+Home, the move to the next or previous article when the focused one leaves, and keeping the place in the enclosing `ScrollArea` (the first article in view keeps its bottom where it was, as its top moves by the line above it; a feed at its end stays there) follow the contract and the Phoenix hook. Which article holds a focused control comes from the order the widgets took the frame before. The feed's and each article's nodes take their bounds from the crate's bounded scope, as egui gives a `Ui`'s node none. Side-by-side, headless, light and dark, at 738 wide against the catalogue's Activity feed at rest, with entry 18 focused, and loading before the first: the articles at 0 and 127.5, 127.5 and 128.5 tall, the line between them, the ring inside the article and the 45-point loading row match; only the text's and the button corners' antialiasing differs. Gaps: egui cannot name an article from what it draws, so the application gives each article's label and description words, where Phoenix takes them from the byline and body slots. A text input, `atoms::Select` and `atoms::MultiSelect` keep the feed's keys, as the contract's text-entry controls do; egui has no editable element besides a text input. |
| `message` | `molecules::Message`, `molecules::message_marker` | Built, gaps | Contract: "Message". `Message::start` and `Message::end` take the speaker with the words, so a start or end message cannot be made without one; `message_marker` is the center side, with no speaker, surface or builder for the parts it does not have. A message is an Article whose nodes read speaker, time, words, status and note in that order; the time is a timestamp in the application's words, a `Time` node in tabular figures, and the marker a `Paragraph`, each named by its words. A control in the note is drawn with `show_with_note`. The surface is no wider than its contents and at most 85% of the width it is drawn in, and contents that wrap make it that wide, as in a browser; the words keep their line breaks, and a word too long for the line, such as a long link, wraps anywhere. An end message is placed by the width it took the pass before, so a change of its width draws the frame again. Side-by-side, headless, light and dark, at 738 wide against the catalogue's example (a day marker, Ada's two lines with a long link, a sent message, a failed message with "Try again", and a marker): every surface's place and size match to a tenth of a point, among them 586.9 by 90, 175.5 by 91 and 206 by 128.5; only the text's antialiasing differs. Gap: AccessKit has no machine-readable value for a time, so the `Time` node carries only the application's words, where Phoenix's `time` element also has its `datetime`. |
| `trace` | `molecules::Trace`, `molecules::TraceSteps`, `molecules::StepState` | Built, gaps | Contract: "Trace". Its steps are drawn with the step list's row, so their rows, icons and words cannot drift from `StepList`'s, and it marks no step current. The application owns whether the trace and each step with details are open, through `&mut bool`s, and each step's state; the steps are drawn in the order `show`'s closure gives them. The trace's button is `atoms::disclosure`, and controls an ordered `List` of `ListItem`s that exists only while it is open. A step with details has a disclosure button at the normal weight, which controls its details; a step without details is a `Label` node, indented to the words of a step's button. Each step reads its title, then its state words: a `Status` node, polite, while it is running, and a `Label` otherwise; the ring and icons have no node. The words `running_label`, `done_label` and `failed_label` default to "Running", "Done" and "Failed". Side-by-side, headless, light and dark, at 738 wide against the catalogue's message with an open trace (a done step with details open, a failed step, a running step) and its working trace: the message (627.3 by 272), the trace's button (601.3 wide), the steps' place and rows (57.5, 31.5 and 57.5 tall), the step buttons, the details, the states and the ring match; only the text's antialiasing differs. Gap: a step's details are words, where Phoenix's slot takes any markup, so the details hold no control and Tab does not go into them. |
| `conversation` | `organisms::Conversation` | Built, gaps | Contract: "Conversation". The application owns the messages, as keys oldest first, and draws each one, usually with `molecules::Message`. The log is a `Log` node named by its label, a polite live region and one Tab stop, with the controls inside the messages after it. Its keys, opening at the newest, following new messages, growth and resizes only while the end is within `foundations::target_size` (24, or 44 when targets are enlarged) of the bottom, `to_newest`, the jump control's words (digits grouped), place (centred, space-3 above the log's bottom edge, with the overlay shadow) and activation, the empty words and the 60% height follow the contract. The count of new messages is of the keys after the newest key when the reader left. The jump control comes after the log in the Tab order, as it is drawn after it. Side-by-side, headless, light and dark, at 738 wide in a 1600-point window against the catalogue's twelve messages: at rest, the 960-point log and the last three messages match; with the focus on the log, scrolled to the oldest and two replies received, the ring inside the log, the messages and the "2 new messages" control (141.6 by 33.5, 914.5 down, with its shadow) match; only the text's and the icon's antialiasing differs. Phoenix counts the rows added since the reader left, and this crate the keys after the newest key then; they differ only when messages are removed while the reader is away. Gap: egui smooths a mouse wheel's scroll on its own, outside the crate; every move the crate makes is instant. |
| `attachments` | `organisms::Attachments`, `AttachedFile`, `FileState`, `AttachmentsOutput` | Built, gaps | Contract: "Attachments". The application owns the files, with a key each, and their states; a ready file's name is a link when `opens` is set, reported through `AttachmentsOutput::opened`, since egui has no URL to follow; with `removable`, each file's remove button is reported through `removed`. The group is a `Group` node named by its label, around a `List` of `ListItem`s; each file reads its name or progress, kind, size, error words and remove button in that order, and the icons have no node. The group takes the focus only from the crate: it is focusable while it holds the focus, so Tab and Shift+Tab never reach it. The focus moves, the empty words with the focus ring around them, the progress named "Uploading" and the name, and long names wrapping anywhere follow the contract. In a message's note, which fits its contents as a CSS box does, the files take the width they need or the width of the rest of the message; elsewhere they fill the width. Each row's words are placed by the height they took the pass before, so a change of height draws the frame again. Side-by-side, headless, light and dark, at 738 wide against the catalogue's message with two files and its list of a ready, an uploading and a failed file: the message (301.9 by 201), the rows (60, 71.5 and 75 tall), the 24-point links, the progress, the icons and the 32-point remove buttons match; only text antialiasing differs, and egui's text sits up to a point lower than the browser's. Gap: Phoenix's group is focusable by script with `tabindex="-1"`; egui has no such state, so the group is focusable only while it has the focus. |
| `composer` | `organisms::Composer`, `ComposerOutput` | Built, gaps | Contract: "Composer". The application owns the message, a `&mut String`, and whether Send is disabled; `ComposerOutput::sent` reports a send by Enter or by Send, and the application takes the message and clears it, or keeps it and sets `error`. The box is `molecules::Field` as a text area, so it is named by its label and described by the hint, then the error; Send is a primary `atoms::Button`, disabled with `send_disabled`, at the inline end of a row space-2 below the field. The composer takes Enter from the box's events before egui's text edit sees them, while the box has the focus: Enter, Ctrl+Enter and Cmd+Enter send when the message is not only spaces and Send is enabled, and otherwise do nothing; Shift+Enter and Alt+Enter stay with the text edit, which starts a line. A send from Send moves the focus to the box, as Phoenix's hook does on a submit from inside the composer; a message taken while the focus is elsewhere leaves the focus there. Input methods: the composer follows egui's `Event::Ime` events in order, so the box is composing from a non-empty `Preedit` until a `Commit` or an empty `Preedit`, and every Enter while it composes is the input method's: it neither sends nor starts a line. The tests inject those events into egui's own text edit headless (a dead-key composition, its commit, and a composition that ends empty) and press Enter and Shift+Enter around them. They do not test a platform's input method: whether eframe and winit on a given system deliver the Enter that ends a composition as a key event at all, and in which order against the `Commit`. An Enter that arrives after the `Commit` in the same frame sends. That needs a person with an input method, such as Japanese Kana on macOS. Side-by-side, headless, light and dark, at 738 wide against the catalogue's example with a taken message and "/help" refused with the focus in the box: the label (85 down), the box (114 down, 74.5 tall, with the focus ring), the hint (196.5), the error (222.5), Send (683 across, 248.5 down, 55 by 33.5) and the switch match; only the text's antialiasing, egui's caret and the browser's resize grip differ. The side-by-side found three faults outside the composer, fixed before it: a primary button's border, a text area's line height and a field's gaps in a stack. Gaps: egui has no form, so Send is a plain button, where Phoenix's submits the application's form; AccessKit reads it as a button, as a browser reads a submit button. The box cannot be resized by dragging, where a browser's text area has a resize grip. |
| `drop_zone` | `organisms::DropZone`, `DropZoneOutput` | Built, gaps | Contract: "Drop zone". A `Group` named by its title and described by its hint and error, on the canvas in a dashed line border with panel corners and `space-6` padding; the upload icon, the title in the emphasis, "or" in muted words and "Choose files", a secondary button, are centred in a column, then the hint and error, which also describe the button, and the error makes it invalid. While files are dragged over it, it is the selected surface in a solid selected-cue border. "Choose files" is the one Tab stop; Enter, Space or a click report `choose`. Files dropped on the zone come back in `dropped`, as egui's `DroppedFile`s; which are accepted is the application's. Nothing is a live region. Side-by-side, headless, light against the catalogue's "drop_zone in use" with files over it: the zone, its surfaces, the icon, words and button match. Gaps: egui has no file chooser, so `choose` is a hook and the application opens the platform's chooser (the `rfd` crate, for example), which the contract has the browser's file input do; the crate takes on no chooser dependency. egui reports only that files hover over the window, not where, so the zone takes the drag over and the drop at the pointer's last position inside it, and while the platform gives no pointer position during a drag, any drag over the window counts as over the zone. |
| `reorderable_list` | `organisms::ReorderableList`, `ReorderableItem`, `Reordered`, `ReorderableListOutput`, `ReorderableListWords` | Built, gaps | Contract: "Reorderable list". The application owns the order, as keyed items with labels, and draws each item's content; a drop away from the start comes back in `reordered` with the position counted from 1, and a drop at the start sends nothing. The order drawn next is the truth, so a refused move goes back; when the order changes while an item is picked up, it stays picked up at its new place, and Escape returns it there. The hint is small muted words above a `List` named by the label and described by the hint; each item is a `ListItem`, paper in a line border with panel corners and `space-2` padding, `space-2` apart, with its move button, `molecules::IconButton` with the grip-vertical icon as a toggle named "Move" and the label and described by the hint, at the start and the content after it, centred on each other. The picked-up item is the selected surface in the selected cue's border, and its button is pressed. Space, Enter or a click pick up and drop; Up, Down, Home and End move while the button has the focus, which `keys::ArrowsStay` leaves on it; Escape (which egui takes the focus away for, so the list gives it back), the focus leaving the button, or a press anywhere but the button cancel. A drag from a move button picks the item up, moves it to the place under the pointer and drops it on release, and the cursor shows grab and grabbing. Every pick-up, move, drop and cancel is said in a polite, atomic `Status` node with no visible words. Side-by-side, headless, light against the catalogue's "reorderable_list in use": the hint, the 50-point rows 8 apart, the move button's place and the item's words match. A headless render in the dark appearance, with Invoices picked up and moved, shows the selected surface, the selected cue's border and the pressed button. Gap: egui has no cancelled drag, since a pointer leaving the window does not end one, so a drag the platform cancels ends only on release and drops the item there; Escape during a drag still puts it back. |

## Platform differences

These are egui's, not a component's, so no row above carries them.

- **Line height.** Armature's prose wraps at a 1.5 line height, inherited
  from the app shell and every panel: 21 points at 14. egui sets a line
  height on each piece of text, not on a `Ui`, so a plain `ui.label` wraps
  at the font's own height, 17 points at 14 and 16 at 13. Every
  component sets Armature's line height on the words it draws
  (`tests/line_height.rs`). The application's own words inside panels,
  dialogs, sheets and notices take it from `atoms::Paragraph`, Armature's
  base prose: ink or muted at a 1.5 line height, in the base size, or the control size inside a notice, as Armature's notice sets it. Armature has no
  prose component; the paragraph is the egui counterpart of its inherited
  styling. Text an application draws with `ui.label` stays at egui's font
  height.

## Counts

| State | Count |
| --- | --- |
| Built | 55 |
| Built, gaps | 18 |
| Missing | 1 |
| Web only | 0 |

## Accessibility on macOS

The kittest tests read AccessKit's tree inside the process. This section
records what the macOS accessibility API showed for the same tree, read from
outside the process. Update it when you repeat the check.

Method: the gallery (`cargo run --example gallery`, a debug build of eframe
0.38 with AccessKit) on macOS 27.2, read through System Events with
JavaScript for Automation: every element's role, subrole, title, value,
enabled state and help, and every attribute of chosen elements. Checked on
2026-12-04 and again after the fixes below. The screen locked partway
through the first pass, so it is partial.

What macOS shows as Armature intends:

- Roles and names. The theme switch and both radio groups are
  `AXRadioGroup`s named by their legends, with `AXRadioButton`s named by
  their labels and checked as the application set them. Switches are
  `AXCheckBox` with the `AXSwitch` subrole. The checkbox, text field, text
  area and select (`AXPopUpButton` with the chosen words as its value) are
  named by their visible labels. Links, buttons and headings have their
  words. Panels are `AXLandmarkRegion`s, the inspector details an
  `AXLandmarkComplementary` named by its heading, and pagination an
  `AXLandmarkNavigation`.
- Descriptions. A hint and an error reach `AXHelp`: the name field has "The
  name people use for it. Enter a name.", and the Delivery group its hint.
- Disabled states. The locked switch, Collect in store, Finish export and
  Previous have `AXEnabled` false.
- Progress. Each bar is an `AXProgressIndicator` named by its label, with
  `AXMinValue` 0, `AXMaxValue`, and the value words as `AXValue`.
- Status. The result count, the pagination range and both spinners are
  groups with the `AXApplicationStatus` subrole.

Defects that were ours, fixed and checked again on macOS on 2026-12-04:

- Frames. egui writes bounds only for a widget that can take the focus, so
  every group, region, landmark and table row had none, and macOS reported
  empty frames (the radio groups) or frames placed by the nearest bounded
  ancestor. Scopes and rows now write their rectangle (`a11y::bounds`). The
  name field is at y = 314 in a window at y = 128, and the Delivery radio
  group has a 191 by 175 frame. Two zero-size elements remain, both
  intended: the inspectors' selection status, which is not drawn, and egui's
  own `GenericContainer`, which macOS shows as `AXUnknown`.
- Tables. A heading or cell that could not take the focus wrote its node
  before it was a widget of its row, so the node hung from the root of the
  tree. Each `AXRow` now holds its three `AXCell`s.
- Live regions. AccessKit's macOS adapter announces a live region by its own
  name (`NodeWrapper::label`) when it is added or its name changes, and reads
  no text inside it. `result_notice` and the toast stack's regions had no
  name, so they could announce nothing. They are named by their words now.
  The count status, pagination range and spinner were already named.

Upstream, in accesskit_macos 0.27.2 (eframe 0.38's adapter). AccessKit `main`
on 2026-11-22 has the same code, so no released version fixes these:

- Expanded state: the adapter has no `AXExpanded` (or any disclosure)
  attribute, so the collapsibles and the select say neither expanded nor
  collapsed. No AccessKit issue covers macOS; #824 and #665 cover AT-SPI,
  and #824 says macOS exposes it, which the 0.27.2 source does not.
- Invalid state: no `AXInvalid` attribute. The error words reach `AXHelp`.
  #858 covers AT-SPI only; no issue covers macOS.
- Tree structure: the adapter maps `Tree` to `AXOutline` and `TreeItem` to
  `AXRow` with the `AXOutlineRow` subrole, but has no
  `AXDisclosureLevel`, `AXDisclosing`, `AXDisclosedRows` or `AXIndex`, so
  VoiceOver hears a tree view's nodes without their level, expanded state,
  position or set size. It maps `TreeGrid` to `AXTable`, and `Feed` to
  `AXUnknown`. The tree writes AccessKit's properties, which the Windows
  and Linux adapters map, and adds no description to stand in for them on
  macOS, which would be announced twice elsewhere. Read from the 0.27.2
  source and from AccessKit's main branch on 2026-12-08, which has the same
  gap; not yet checked on a running tree. This is an upstream gap, left as
  it is by Stacey's decision: no contribution to AccessKit and no
  description workaround. No AccessKit issue covers it, and none is filed.
- Busy state: no attribute for `busy`. The busy button's spinner words are
  its description. No issue found.
- Table structure: `AXRows` is answered only for a container with selectable
  children (a list box or grid), never for an `AXTable`, and there is no
  `AXRowCount` or `AXIndex`. #871 (open) covers counts and indices; #10
  (open) covers computed table information.
- Polite announcements: VoiceOver drops an announcement at medium priority
  while it is speaking. #852 (open).
- Actions: eframe parks AccessKit action requests and the first tree request
  while its window is occluded or minimized, so `AXPress` from another
  process does nothing until the window is shown. egui #8671 (open). With
  the window in front, `AXPress` on the theme radios worked. Read back at
  once, each radio's checked state showed the press before, not the one just
  made. In-process the tree is current after the frames egui asks for (the
  kittest test `a_theme_chosen_by_assistive_technology_is_checked_in_the_next_tree`),
  so the lag is between eframe and the window: cause not verified. Pending a
  window session (below).

Load, ours and fixed in code; not yet measured again on macOS: the spinner
and the indeterminate bar asked egui for a frame at every frame the display
offered, and egui rebuilds the whole interface each frame, so the gallery
used 60 to 75 percent of a core in the debug build. Each now asks for its
next frame when it will have moved 2 points, between 10 and 60 frames a
second, and asks for none while out of sight. The spinner's ring is drawn
about 22 times a second. The bar's segment crosses the bar once a second,
which needs the 60 frames a second cap at any width over about 170 points,
so while a bar is in sight the gallery still draws 60 frames a second. egui
cannot redraw only the bar: every frame runs the whole interface. The CPU
measurement is pending a window session (below).

Not a defect:

- List rows are `AXStaticText` with `AXSelected`. AccessKit maps
  `ListBoxOption` to static text, as Chromium does for `option`, and
  VoiceOver reads the selection.

Pending a window session, with the gallery started by
`ARMATURE_GALLERY_BACKGROUND=1 cargo run --example gallery`, which opens it
without taking the focus:

- The gallery's CPU use while the spinner and the indeterminate bar turn,
  against the 60 to 75 percent measured before the pacing.
- Whether a radio's checked state reaches macOS one press late after
  `AXPress`.

Not checked, and left for a person with VoiceOver:

- Announcements: the result count, `result_notice`, toasts, and a radio
  checked by an arrow key.
- Activation with VO+Space on buttons, switches, radios and the
  collapsibles, and whether the focus follows the VoiceOver cursor.
- What VoiceOver says for a busy button, a disabled switch, a collapsible's
  state and an invalid field.
- Table navigation in `TableInspector`, and dialogs and sheets, which this
  pass did not open.
- Enter in `organisms::Composer` while a real input method composes, such
  as Japanese Kana on macOS: that it ends the composition and neither sends
  nor starts a line. The tests inject egui's input method events, not the
  platform's.
