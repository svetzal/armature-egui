# Armature UX contract

This file is replicated, byte for byte, in two repositories:

- `armature`: the Phoenix library, published to Hex.
- `armature-egui`: the egui library, published to crates.io.

Both copies must be identical. `scripts/check-ux-contract` compares this file
and the shared block in `AGENTS.md` with the sibling repository's `main`, and
the gate fails when they differ. Change both copies in the same session.

## Intent

Armature is one design system with two implementations. A person who uses an
application built with either library sees the same thing and does the same
things to get the same result. A developer who uses either library writes code
that is natural to their platform.

So the two libraries are idiomatic in their language and in parity in their
user experience. They share token roles, component names, appearance and
behaviour. They do not share code.

(Stacey, 2026-12-03 and 2026-12-04.)

## What must match

1. **Appearance.** Token values, colours in light and dark, the type scale and
   weights (Barlow 400 and 600), spacing, radii, borders, dividers, row and
   control heights, focus rings, and the hover, selected and disabled states.
   Every weight Armature uses is a Barlow face it ships, so neither library
   ever synthesizes a weight. The faces are Barlow 400 and 600; the brand
   uses 600.
2. **Keyboard behaviour.** Each interactive component implements the keyboard
   model of its [WAI-ARIA APG](https://www.w3.org/WAI/ARIA/apg/patterns/)
   pattern: its Tab stops, the keys that move focus inside it, and the keys
   that act. A composite widget is one Tab stop with arrow keys inside it.
   Full keyboard behaviour is the norm, not the exception.
3. **Interaction behaviour.** What a component does in response to a person:
   when selection changes, where focus goes after an action, what an empty or
   no-results state shows, when a control is disabled but still focusable, and
   what closes an overlay.
4. **Semantics.** Accessible names, roles, states and live-region
   announcements, through ARIA on the web and AccessKit in egui.
5. **Words.** Every default word a person reads. Each one is a parameter, so an
   application can translate it.

## What may differ

- **API shape.** Phoenix uses attrs, slots and LiveView events. egui uses
  `&mut Ui`, builders, closures and returned intents. Neither imitates the
  other.
- **Platform-only mechanisms.** Examples are skip links, JavaScript hooks,
  woff2 fonts and pointer-type media queries. Each library records a mechanism
  it cannot match as a known gap with the reason: Armature in
  `guides/components.md`, armature-egui in `PARITY.md`.

## Where the truth lives

- **This file** is the source of truth for behaviour, keys, semantics and
  default words. Change it first, then both implementations.
- **Armature's stylesheet** (`priv/static/armature.css`) is the source of
  truth for token values. armature-egui transcribes them into
  `src/foundations.rs`.
- **Armature's Phoenix catalogue** is the visual reference. armature-egui
  matches it.

## How to change the UX

1. Edit this file in one repository. Copy it unchanged to the other.
2. Implement the change in both libraries, or record it as pending in
   armature-egui's `PARITY.md`, with the component and the missing behaviour.
3. Test each key in each library: Playwright for Armature and egui_kittest for
   armature-egui.
4. Compare screenshots of both libraries side by side, in light and dark, for
   every state the change affects.
5. Record the change in each CHANGELOG.

A component that exists in only one library is a parity gap until the other
has it or this file says why it is platform-only.

## Component contracts

Each entry gives the APG pattern, the keys, the semantics and the default
words. Behaviour not listed here follows the APG pattern.

### Text field and textarea

- **Pattern:** the native text input and textarea. No APG pattern applies.
- **Appearance:** placeholder text is muted.

### Number, date and time fields

- **Pattern:** the native number, date, time and date-and-time
  (`datetime-local`) inputs, which follow the browser. No APG pattern
  applies. `min`, `max` and `step` bound them. "A date or time" below
  includes a date and time.
- **Keys:**
  - **Tab, Shift+Tab:** a number is one Tab stop. In a date or time, Tab
    and Shift+Tab move between its parts (year, month and day; hour and
    minute) before they leave it. A date and time has the date's parts in
    the date's order, then the time's parts: on an en-CA system year, month,
    day, hour, minute, then AM/PM on a 12-hour clock.
  - **Up, Down:** on a number, step by `step` (default 1), counted from
    `min`, and stay within `min` and `max`. A number outside its bounds
    steps only toward them: the first step goes to the nearest value inside
    them that is a whole number of steps from `min`, and a step away does
    nothing. With `min` 1, `max` 10 and `step` 3, Down from 12 gives 10, then
    7, and Up from 12 leaves 12; Up from -2 gives 1, and Down from -2 leaves
    -2.
  - **Up, Down:** on a date or time, change the focused part by one and wrap
    around. The year wraps within the years from `min` to `max`; from a year
    outside them, Up goes to the year of `min` and Down to the year of
    `max`. The other parts are not held
    within the bounds, so a stepped date or time can be outside them. A
    part wraps without carrying into the next: in a date and time, Up on
    the hour from 23:30 gives 00:30 on the same day. On the AM/PM part,
    Up and Down switch between AM and PM; an empty AM/PM goes to AM on Up
    and PM on Down.
  - **Up, Down on an empty part:** a month, day, hour or minute goes to its
    least value on Up and its greatest on Down: month 1 and 12, day 1 and
    31, minute 00 and 59, and hour 1 and 12 on a 12-hour clock or 0 and 23
    on a 24-hour clock. An empty year on Up goes to the year of `min`; with
    no `min`, to the current year, or to year 1 if the current year is after
    `max`. On Down it goes to the year of `max`; with no `max`, to the
    current year, or to year 275760 if the current year is before `min`.
  - **Digits:** type into the focused part. The part moves on to the next
    part when it is complete, that is when no further digit can give a value
    in its range: a month after 2 to 9 or after two digits, an hour after 2
    to 9 or two digits on a 12-hour clock. A year takes up to six digits,
    so a four-digit year stays in the year until Tab.
  - **Backspace, Delete:** empty the whole focused part, and with it the
    value.
- **Behaviour:** a date, time or date and time is typed. It has no picker
  button and no Tab stop beyond its parts; the date picker is how a person
  gets a calendar. A tap on a touch screen still focuses the input and
  leaves the platform's own picker to the platform. The day wraps from 31
  to 1 whatever the month. Changing the
  month never changes the day, so 2028-01-31 with Up on the month shows 02
  and 31, and the value is empty. Any part left empty, or a day the month
  does not have, makes the value empty. A time shows a seconds part when the
  value's seconds are not zero, or when `step` is not a whole number of
  minutes; 10:30:00 shows no seconds. A date and time does the same, and
  its value drops zero seconds: 2028-03-15T10:30:00 reads back as
  2028-03-15T10:30. A time or a date and time with no seconds counts as
  :00 against `min` and `max`, and so does a bound with no seconds:
  10:30:00 is not after a `max` of 10:30, and 10:30:01 is. A value outside
  `min` and `max` stays as entered. The
  application shows its own error if it wants one, with `field`'s
  `errors`.
- **Semantics:** a number, date, time or date and time outside its bounds
  is invalid for assistive technology, as the browser reports a range
  underflow or overflow, with no `aria-invalid` from Armature.
- **Appearance:** as a text field. A value outside its bounds draws no
  error border, because Armature draws the error border only for
  `aria-invalid`, not for `:invalid`. An input with every part empty is
  muted, like a placeholder; once any part has a value, all parts are ink.
  The separators between the parts follow the browser's locale. On an
  en-CA system: "-" between the year, month and day; ", " between the date
  and the time; ":" between the hour, minute and second; and a space before
  AM/PM. 2028-03-15T10:30 shows as "2028-03-15, 10:30 AM".
- **Words:** none.

### Calendar

- **Pattern:** the grid of the APG Date Picker Dialog, used in a page or in
  the date picker.
- **Keys:**
  - **Tab, Shift+Tab:** the previous-month button, the next-month button
    and the grid are three Tab stops, in that order. The grid's Tab stop is
    the selected day if the month shows it, else today if the month shows
    it, else the first enabled day, else the first day of the month.
  - **Left, Right:** move focus to the previous or next day.
  - **Up, Down:** move focus to the same weekday in the previous or next
    week.
  - **Home, End:** move focus to the first or last day of the week.
  - **Page Up, Page Down:** move focus to the same day of the previous or
    next month. **Shift+Page Up, Shift+Page Down** move it by a year. Where
    that month is shorter, focus goes to its last day. They stop at the
    month that holds `min` or `max`: where the new day's month has no day
    from `min` to `max`, focus goes to `min` or `max`, whichever it passed.
  - **At the bounds:** an arrow, Home or End that would move focus into a
    month with no day from `min` to `max` does nothing.
  - **Enter, Space:** choose the focused day. On a disabled day they do
    nothing.
  - **Enter, Space on a month button:** show the previous or next month.
    Focus stays on the button. On a disabled month button they do nothing.
- **Behaviour:** the application owns the month shown and the selected day.
  When focus moves to a day in another month, that month shows and the day
  keeps focus. A day before `min` or after `max` is disabled: it is
  focusable and cannot be chosen. The calendar never shows a month with no
  day from `min` to `max`; given one, it shows the month of the nearer
  bound. The previous-month button is disabled while the month shown holds
  `min`, and the next-month button while it holds `max`, as pagination's
  boundary buttons: a disabled month button stays focusable, focus does not
  move when it becomes disabled, and activating it does nothing. Inside the
  month of `min` or `max`, the days outside them stay disabled and
  focusable. A click on an enabled day chooses it. The week starts on
  Sunday unless the application names another day.
- **Semantics:** a grid named by the month heading, with one column header
  per weekday that carries the full weekday name. Each day is a gridcell
  that holds a button named by its day number; the selected day's gridcell
  is selected, today's button is the current date, and a disabled day's
  button is disabled. The days of the adjacent months that fill the first
  and last weeks are shown but are not buttons and are hidden from
  assistive technology. The month heading is a polite live region, so a
  new month is announced. The month buttons are named by their labels, and
  a disabled month button is disabled for assistive technology but stays
  focusable.
- **Appearance:** a heading row holds the month and year, with the
  previous-month button at its inline start and the next-month button at
  its inline end, as icon buttons with chevrons. Below it, seven columns
  of weekday abbreviations in muted words, then one row per week. A day is
  a square cell, `max(--armature-control-height-compact,
  --armature-target-size)` on a side, with its number centred, and
  `--armature-radius-base` corners.
  - **Hover:** an enabled day shows the `--armature-hover` surface.
  - **Today:** ink words and an inset `--armature-border-width` ring in
    `--armature-selected-cue`.
  - **Selected:** an `--armature-accent` fill with `--armature-on-accent`
    words at `--armature-weight-emphasis`. Selected today keeps the fill.
  - **Disabled:** muted words with a line through them, and the
    not-allowed cursor.
  - **Adjacent month:** muted words, with no ring, fill or hover.
  - **Disabled month button:** as a disabled pagination button: a dashed
    border, muted words and the not-allowed cursor.
  - **Focus:** the standard focus ring, drawn inside the cell so
    neighbouring cells do not hide it.
  - No motion when the month changes.
- **Words:** month names, weekday names, weekday abbreviations, and the
  month buttons' labels are parameters. Defaults: the English month names,
  "Sunday" to "Saturday", "Su" to "Sa", "Previous month" and "Next month".

### Date picker

- **Pattern:** the APG Date Picker Dialog: the native date input of
  "Number, date and time fields", with a calendar button that opens the
  calendar in a dialog.
- **Keys:**
  - **The input:** as in "Number, date and time fields". The input and the
    calendar button are two Tab stops.
  - **Enter, Space on the calendar button:** open the dialog and focus the
    selected day: the input's date if it has one, else today. A date in a
    month with no day from `min` to `max` gives way to the nearer bound.
  - **In the dialog:** the calendar's keys. Tab and Shift+Tab move between
    the month buttons and the grid and wrap inside the dialog.
  - **Enter, Space on a day:** fill the input with that date, close the
    dialog and return focus to the calendar button.
  - **Escape:** close the dialog without a change and return focus to the
    calendar button.
- **Behaviour:** the dialog opens below the input. It shows the month of
  the input's date, else today's month. Choosing a day sets the input's
  value and sends the input's input and change events, so a form sees it as
  typed. The calendar takes the input's `min` and `max` as its own: it
  disables the days outside them, and its month buttons and keys stop at
  their months. A click outside the dialog closes it without a change and
  leaves focus where the click put it. The dialog stays open across a redraw. The
  browser's own picker indicator is not shown.
- **Semantics:** the calendar button has a dialog popup and an expanded
  state, and is named by its label. The dialog is modal and named by the
  same label; it holds the calendar.
- **Appearance:** the calendar button is an icon button with a calendar
  icon, at the input's inline end, inside the field's row. The dialog is a
  panel with the `--armature-paper` surface, a `--armature-line` border,
  `--armature-radius-panel` corners and `--armature-space-3` padding,
  `--armature-space-1` below the input and aligned to its inline start,
  with no dimmed page. It casts the overlay shadow: no offset across,
  `--armature-space-1` down, a `--armature-space-3` blur, in
  `--armature-shadow`. The input's
  label, hint and errors are as in every field.
- **Words:** "Choose date" for the calendar button and the dialog. The
  calendar's words are as in "Calendar".

### Checkbox field

- **Pattern:** APG Checkbox, dual-state, on the native checkbox.
- **Keys:**
  - **Tab:** the box is one Tab stop. A disabled box is not.
  - **Space:** checks or unchecks the box.
- **Behaviour:** a click on the label checks or unchecks the box. An
  unchecked box submits "false"; a checked box submits "true"; a disabled box
  submits nothing. The mixed state is not part of the field: no field or
  group in a consumer needs it, and selection in Armature is single-select.
  Add it here when a "select all" group needs it.
- **Semantics:** a checkbox named by its visible label, described by its hint
  and errors, and invalid while it has errors.
- **Appearance:** a square box, `--armature-space-4` on a side, in the accent
  colour, before its label in one row at least `--armature-target-size` tall.
  A disabled checkbox's label is muted, as a disabled switch's or radio's
  is. The hint and errors sit below the row, as in every field.
- **Words:** none by default. The label is required.

### Switch field

- **Pattern:** APG Switch, on a native checkbox with the switch role.
- **Keys:**
  - **Tab:** the switch is one Tab stop. A disabled switch is not.
  - **Space:** turns the switch on or off. Enter does nothing, as on the
    native checkbox; the APG makes Enter optional.
- **Behaviour:** a switch acts at once. The application applies the setting
  when it changes, with no Save step; for a choice that waits for a Save,
  use a checkbox. A click on the label turns the switch on or off. An off
  switch submits "false", an on switch "true", a disabled switch nothing.
- **Semantics:** a switch named by its visible label, checked when on,
  described by its hint and errors, and invalid while it has errors. The
  label does not change with the state.
- **Appearance:** a track twice as wide as it is tall, before its label in
  one row at least `--armature-target-size` tall, with a round thumb inside
  it. Off: a `--armature-recessed` track with a `--armature-control-border`
  border and the thumb at the inline start. On: an `--armature-accent` track
  and the thumb at the inline end, so the state is a position as well as a
  colour. A disabled switch has a dashed border and a muted thumb on the
  canvas colour, and its label is muted, as a disabled checkbox's or radio's
  is. The hint and errors sit below the row, as in every field.
- **Words:** none by default. The label is required. The switch shows no
  "On" or "Off" words; the label names the setting.

### Slider field

- **Pattern:** APG Slider, single thumb and horizontal, on a native range
  input. A range with two thumbs is left out for now: a native input has
  one thumb, and a range of two values can be two sliders until a product
  needs one control.
- **Keys:**
  - **Tab:** the slider is one Tab stop. A disabled slider is not.
  - **Right, Up:** increase the value by one step. **Left, Down:** decrease
    it by one step. In a right-to-left page, Left and Right move the thumb
    in their direction, so Left increases the value.
  - **Page Up, Page Down:** increase or decrease the value by a tenth of
    the range, and by at least one step.
  - **Home, End:** set the minimum or the maximum.
  - Every key stops at the minimum and the maximum.
- **Pointer:** a press on the track moves the thumb there, and a drag moves
  it with the pointer, on the steps.
- **Behaviour:** the value changes as the thumb moves, and the application
  receives each change, as for any field. The minimum, maximum and step are
  the application's; the step is 1 unless it sets one.
- **Semantics:** a slider named by its visible label, with its value,
  minimum and maximum, described by its hint and errors, and invalid while
  it has errors. Its value text is the value with the application's unit,
  such as "40%".
- **Appearance:**
  - The label row has the label at the inline start and the current value,
    with its unit, in tabular figures at the inline end. The value follows
    the thumb as it moves.
  - Below it, a track `--armature-space-1` tall with round ends spans the
    field: `--armature-line` from the thumb to the maximum and
    `--armature-accent` from the minimum to the thumb. The thumb is a
    circle `--armature-space-4` across in `--armature-accent` with a
    `--armature-paper` ring `--armature-border-width` wide. The control is
    at least `--armature-target-size` tall. The focus ring is drawn around
    the thumb.
  - An invalid slider draws the error border around the control, like
    other invalid inputs: `--armature-error-emphasis` at twice
    `--armature-border-width`.
  - A disabled slider has a muted track and thumb, and its label and value
    are muted. The hint and errors sit below, as in every field.
- **Words:** none by default. The label is required. The unit, such as "%"
  or " km", is the application's.

### Radio group

- **Pattern:** APG Radio Group, on native radios in a fieldset.
- **Keys:**
  - **Tab:** the group is one Tab stop, on the checked radio. With none
    checked, Tab lands on the first radio and Shift+Tab on the last.
  - **Down, Right:** move to the next radio and check it, and wrap.
  - **Up, Left:** move to the previous radio and check it, and wrap.
  - **Space:** checks the focused radio when none is checked.
  - A disabled radio is skipped.
  - The cards layout has the same keys.
- **Behaviour:** one radio is checked at a time, and the application owns
  which. A click on a radio's label checks it. The radios stand one per
  row, in the order the application gives.
  - An option can have a description: one line under its label that
    explains the choice.
  - **Cards:** a second layout, for choices that need their descriptions
    to be compared. Each option is a card that holds its radio, its label
    and its description, and a click anywhere on a card checks its radio.
    The cards fill the row in equal columns at least
    `--armature-layout-min-width` wide, in the order the application gives,
    and stack one per row when the row is narrower.
- **Semantics:** a group named by its visible legend and described by its
  hint and errors; each radio named by its label and described by its
  description; each radio invalid while the group has errors.
- **Appearance:** the legend in the field label's style above the radios.
  Each radio is a native circle, `--armature-space-4` across, in the accent
  colour, before its label in a row at least `--armature-target-size` tall.
  A disabled radio's label is muted. The hint and errors sit below the
  radios, as in every field.
  - A description is `--armature-text-small` in `--armature-muted`, directly
    below its label and aligned with it.
  - A card is `--armature-paper` with a `--armature-border-width` border in
    `--armature-line`, `--armature-radius-panel` corners and
    `--armature-space-3` padding, `--armature-space-2` from the next card.
    Its radio is at the inline start of the label's line. Under the pointer
    a card is `--armature-hover`. A checked card is `--armature-selected`
    in a `--armature-selected-cue` border, and its radio is checked, so the
    state does not rest on colour. The focus ring of a focused radio is
    drawn around its card. A disabled card is `--armature-canvas` with a
    dashed border, and its words are muted.
- **Words:** none by default. The legend and each radio's label are
  required; the descriptions come from the application.

### Combobox field

- **Pattern:** the APG Combobox with a listbox popup and list autocomplete
  with manual selection. A person types words, the application gives the
  options that match them, and the person chooses one. The field's value is
  the chosen option, never the typed words.
- **Keys:**
  - **Tab, Shift+Tab:** the input is one Tab stop. The popup and the clear
    button are not Tab stops. Tab and Shift+Tab never choose: they close the
    popup and move on, as leaving the field does (see Behaviour).
  - **A printable character, Backspace, Delete:** edit the words as in a text
    input. Any visual focus on an option goes back to the input. The popup
    opens with the options the application gives for the new words.
  - **Down:** with the popup closed, opens it and puts visual focus on the
    first option. With it open, moves visual focus to the next option, and
    from the last option to the first.
  - **Up:** with the popup closed, opens it and puts visual focus on the last
    option. With it open, moves visual focus to the previous option, and from
    the first option to the last.
  - **Alt+Down:** opens the popup with no option in visual focus.
  - **Alt+Up:** closes the popup without choosing.
  - **Enter:** with an option in visual focus, chooses it: the input shows
    its words, the popup closes and the input keeps focus. With the popup open
    and no option in visual focus, closes the popup. With the popup closed,
    acts as Enter in a text input, so it can submit the form. Enter never
    submits the form while the popup is open.
  - **Escape:** with the popup open, closes it and keeps the words. With the
    popup closed, empties the input and clears the choice. Escape is
    consumed only when it does one of these; otherwise it passes on. So in
    a dialog, the first Escape closes the popup and not the dialog, and an
    Escape on an empty combobox with no choice closes the dialog.
  - **Home, End, Left, Right:** move the text cursor in the input, as in a
    text input. Any visual focus on an option goes back to the input. They
    never move between options.
  - Focus stays in the input the whole time. Visual focus on an option is
    shown on the option and given to assistive technology, never moved there.
- **Behaviour:**
  - **Filtering:** the application filters. The combobox sends the typed
    words to it as they change, and shows the options it gives back, in its
    order. The options shown stay until the next ones arrive. When new
    options arrive, no option is in visual focus.
  - **Opening:** typing, Down, Up and Alt+Down open the popup, and so does
    a click in the input. Focus arriving by Tab does not.
  - **Selection does not follow focus.** Visual focus on an option changes
    neither the words nor the value. Only Enter on an option, or a click on
    it, chooses.
  - **The chosen option:** the input shows the chosen option's words. The
    form submits the chosen option's value under the field's name, and an
    empty value when nothing is chosen. The application can set the chosen
    option, and the input then shows its words.
  - **Leaving the field** (Tab, Shift+Tab or a click outside) closes the
    popup. If the input is empty, the choice is cleared. Otherwise the input
    shows the chosen option's words again, or empties when nothing is
    chosen, so typed words that were not chosen never stay in the field.
  - **No matches:** when the application gives no options for the words,
    the popup stays open and shows "No matches" in place of the options.
  - **Clearing:** the clear button empties the input, clears the choice,
    closes the popup and puts focus in the input. It shows while the input
    has words or a choice. The keyboard clears with Escape on a closed
    popup.
  - A click on an option chooses it, as Enter does. A click outside the
    field closes the popup, as leaving does.
  - Disabled options are not part of the combobox.
- **Semantics:**
  - The input is a combobox, named by the field's visible label, described
    by its hint and errors, and invalid while it has errors. It has list
    autocomplete, an expanded state, and controls the listbox.
  - The popup is a listbox named by the same label. Each option is named by
    its words and described by its detail. The option in visual
    focus is the input's active descendant and is selected.
  - A polite status announces the number of options each time the popup
    shows new ones: "1 result", "3 results", or "No matches".
  - The clear button is named "Clear" and is not a Tab stop.
- **Appearance:**
  - The input is the text input. The clear button is an icon button with an
    x icon at the input's inline end, inside the field's row. The label, hint
    and errors are as in every field.
  - The popup opens over the page, `--armature-space-1` below the input,
    aligned to the input's inline start and at least as wide as it. It is a
    panel with the `--armature-paper` surface, a `--armature-line` border,
    `--armature-radius-panel` corners and no padding, and it casts the
    overlay shadow, as the date picker's dialog does: no offset across,
    `--armature-space-1` down, a `--armature-space-3` blur, in
    `--armature-shadow`.
  - A row is one line tall, or two when the options have details: one line
    of `--armature-text-base`, plus one of `--armature-text-small` when the
    options have details, at the line height, with `--armature-space-1`
    padding above and below, and never less than `--armature-target-size`.
    The list grows to eight rows; with more than eight options it scrolls,
    and keeps the option in visual focus in view.
  - Each option is such a row, with `--armature-space-3` inline padding: its
    words in `--armature-ink`, and
    an optional detail below them in `--armature-muted` at
    `--armature-text-small`. The option in visual focus has the
    `--armature-selected` background.
  - "No matches" is `--armature-muted` words in a row of the same size.
- **Words:** "No matches", "Clear", and the count: "1 result" and "{count}
  results". Each is a parameter. The label is required. The options' words
  and details come from the application.

### Notice

- **Pattern:** none. A notice is not interactive. Its actions are buttons.
- **Tones:** neutral, success, warning and error. The tone is never shown by
  colour alone, titled or not:
  - **neutral:** no icon and no tone words.
  - **success:** the circle-check icon. Tone words "Success".
  - **warning:** the triangle-alert icon. Tone words "Warning".
  - **error:** the circle-alert icon. Tone words "Error".
- **Semantics:**
  - A success, warning or error notice starts with its tone words, for
    assistive technology only, before its title and content. They are part
    of what a result announces.
  - Static guidance is not a live region. A reported result is a polite
    status, or an assertive alert when its tone is error, read as a whole.
  - The icon is decorative.
- **Appearance:**
  - No surface of its own: it takes the host's surface. The text is
    `--armature-text-control` in `--armature-ink`.
  - A bar `--armature-cue-width` wide at its inline start, in
    `--armature-accent` for neutral and success, `--armature-warning-emphasis`
    for warning and `--armature-error-emphasis` for error.
  - The icon stands at the inline start of the content, at the icon size, in
    the tone's emphasis colour (`--armature-success-emphasis`,
    `--armature-warning-emphasis`, `--armature-error-emphasis`), centred on
    the first line, `--armature-space-2` before the title and content. A
    neutral notice's content starts where the icon would be.
  - The title is optional, at `--armature-weight-emphasis`, above the
    content. Actions follow the content.
- **Words:** the tone words "Success", "Warning" and "Error", each a
  parameter. The title and content come from the application.

### Toast

- **Pattern:** none in the APG. These rules stand in for one.
- **Keys:**
  - **Tab:** each toast's dismiss button is a Tab stop, at the place in the
    page where the application puts the stack. The toast itself is not.
  - **Enter, Space:** on the dismiss button, dismiss the toast.
- **Behaviour:**
  - A toast never takes focus, when it appears or at any other time.
  - Each toast has a dismiss button. When a person dismisses a toast while
    its button has focus, focus returns to the element that had it before
    focus entered the stack.
  - An error toast stays until a person dismisses it (WCAG 2.2.1). Any other
    toast dismisses itself after 8 seconds. Its timer pauses while the
    pointer is over it or focus is in it, and resumes with the time left.
  - The stack sits at the top inline-end corner of the viewport, over the
    page, and shows at most one toast of each kind: connection, error,
    warning, success and info, in that order from the top. A new message of
    a kind replaces the one showing and restarts its timer. At a narrow
    viewport the stack spans the width, inside the page gutter.
  - A connection toast shows while the application is disconnected from its
    server and leaves by itself on reconnection. It has no dismiss button.
- **Phoenix flash:** the `info`, `success`, `warning` and `error` keys of
  the flash become toasts of the same kind and tone; info uses the neutral
  tone. Other keys are not shown. Dismissing a toast, or its timer running
  out, clears its key from the flash.
- **Semantics:** error and connection toasts are in an assertive alert
  region; the others are in a polite status region. Both regions exist
  before any toast arrives, so a new toast is announced. The dismiss button
  is named "Dismiss".
- **Appearance:** a paper surface with a line border and a shadow, the
  notice's tone bar at its inline start and its tone icon, and the dismiss
  button as an icon button at its inline end. No entry or exit motion.
- **Words:** "Dismiss"; "Connection lost" and "Reconnecting…" for the
  connection toast.

### empty_state

- **Pattern:** none. It is not interactive. Its actions are buttons.
- **Appearance:** the title is bold text, not a heading. It has no surface or
  border of its own and takes the host's surface.
- **Title:** optional. With a title, the explanation follows it in
  `--armature-muted`. Without one, the explanation is the one message and
  reads in `--armature-ink`. Neither is a heading, so an empty state never
  changes the page's heading outline, with or without a title.
- **Semantics:** it is never a live region. The change that emptied the
  region announces itself.

### list_inspector and list_row

- **Pattern:** a single-select listbox. Selection follows focus.
- **Keys:**
  - **Tab:** the list is one Tab stop. Tab lands on the selected row, or on
    the first row when no listed row is selected. Shift+Tab leaves the list.
  - **Up, Down:** move one row and select it. They do not wrap.
  - **Home, End:** move to the first or last row and select it.
  - **Enter, Space:** select the focused row.
- **Behaviour:** focus stays on its row across a redraw, and the row scrolls
  into view. After several rapid presses, focus and selection end on the same
  row. "Clear search" returns focus to an empty search field. Selection is not
  changed by a search.
- **Semantics:** a listbox named by the list label. Options have a selected
  state. The result count and the selection status are polite live regions.
- **Appearance:** a row is at least 44 high. A two-line row is 61 high,
  including its 1px divider. The row padding is 12 by 16. The label is 13 at
  weight 600, and the second line is 11 at weight 400 in muted. A selected row
  has the `selected` surface and an `accent` bar. The focus ring is drawn 3
  inside the row and covers the bar.
- **Words:**
  - Search label: "Search records".
  - Clear action: "Clear search".
  - Result count: "N results", with digits grouped.
  - Empty list: "No records to display.", as plain text.
  - No-results title: "No matching records".
  - No-results text: "No records match “QUERY”."
  - Selection status: "No record selected."
  - Inspector title: "Record details".

### Feed

- **Pattern:** the APG Feed: a scrolling list of articles that can load
  more at either end as a person reads, such as an activity stream or a
  conversation. It is not a composite widget, so Tab moves through it in
  page order.
- **Keys:**
  - **Tab, Shift+Tab:** each article is a Tab stop, followed by the
    controls inside it, in page order.
  - **Page Down, Page Up:** with focus on an article or inside one, move
    focus to the next or previous article. On the last or first article,
    when the application has more in that direction, they ask for more,
    and focus moves to the next or previous article when it arrives;
    otherwise they do nothing.
  - **Ctrl+End:** moves focus to the first focusable element after the
    feed. **Ctrl+Home:** moves focus to the focusable element just before
    the feed. Both leave a long feed without moving through it.
  - A text-entry control inside an article (a text area, a text input, a
    select or an editable element) keeps Page Up, Page Down, Ctrl+Home and
    Ctrl+End while it has focus.
- **Behaviour:**
  - The application owns the articles and says whether it has more before
    the first and after the last. Focus that reaches the first or last
    article asks for more in that direction. So does a scroll that brings
    the first or last article into view; a scroll while that article is
    already in view does not, so a feed that opens with an end in view
    loads nothing until the reader moves. Nothing loads on a timer.
  - While articles load or leave, the feed is busy, and a spinner with
    "Loading" shows at the end that is loading. Focus stays where it is.
    The feed stops being busy as soon as the change is complete.
  - Articles added before the first keep the articles in view where they
    are. An article added after the last keeps the feed scrolled to the end
    when it was at the end; otherwise the view stays where it is. The feed
    does not move focus to a new article or announce it.
  - When the focused article leaves, focus moves to the next article, or
    the previous one when it was the last.
  - A feed with no articles and no more to load shows "No items".
- **Semantics:**
  - A feed named by the application's label, busy while articles load or
    leave.
  - Each article is an article, labelled by its own words that tell it
    apart, such as its author and time, and described by its main content.
    It has its position in the feed and the feed's size, or an unknown size
    while more can load.
- **Appearance:** articles stack in one column, divided by
  `--armature-border-width` lines in `--armature-line`, with
  `--armature-space-3` around each article's content. The focus ring is
  drawn inside the article. The loading row is the spinner and
  `--armature-muted` "Loading" words, centred. "No items" is
  `--armature-muted` words. An application can draw its articles
  differently, such as a conversation's messages; the keys, behaviour and
  semantics stay.
- **Words:** "Loading" and "No items", each a parameter. The label is
  required. The article words come from the application.

### Message

- **Pattern:** none in the APG. A message is one turn in a conversation and
  an item in its log. It is not interactive. A control in its note is an
  ordinary button or link.
- **Variants:** the side says whose the message is.
  - **start:** a message from someone other than the reader.
  - **end:** a message from the reader.
  - **center:** a marker: a quiet line about something that happened, such
    as a day ("Today") or photos arriving. A marker has no speaker.
- **Behaviour:** the words keep their own line breaks. A long word or link
  wraps anywhere, so it never makes the conversation wider.
- **Semantics:**
  - A start or end message is an article. It reads in this order: the
    speaker, the time, the words, the status, the note.
  - The speaker is always in words. The side never says who spoke on its
    own, so a start or end message without a speaker is an error.
  - The time is a Timestamp in the application's words.
  - A marker is a paragraph, not an article.
  - A message is never a live region of its own. The conversation's log
    announces it.
- **Appearance:**
  - A start or end message is a surface with a `--armature-border-width`
    border in `--armature-line`, `--armature-radius-panel` corners and
    `--armature-space-3` padding. It is at most 85% of the conversation's
    width. A start message is `--armature-paper`, at the inline start. An
    end message is `--armature-recessed`, at the inline end.
  - The speaker is `--armature-text-small` at weight 600 in
    `--armature-ink`. The time follows it on the same line,
    `--armature-space-2` after it, in `--armature-text-small` and
    `--armature-muted`.
  - The words are `--armature-text-base` in `--armature-ink`,
    `--armature-space-1` below the speaker.
  - The status and the note are `--armature-text-small` in
    `--armature-muted`, `--armature-space-1` below the words. An error
    status is `--armature-error-emphasis`, and its words say what went
    wrong, so colour is never the only cue.
  - A marker has no surface. It is centred, in `--armature-text-small` and
    `--armature-muted`.
- **Words:** the speaker, the time, the words, the status and the note all
  come from the application. None has a default.

### Conversation

- **Pattern:** none in the APG. The ARIA `log` role on a scroll region that
  holds messages, oldest first and newest last. It is a message scroller.
- **Log, not feed:** a conversation must announce a new message when it
  arrives. A log is a polite live region that does this, and a feed must
  not announce new articles. A feed also makes each article a Tab stop,
  which in a long conversation puts every message between the reader and
  the controls after it. So a conversation keeps the feed's article for each
  message (see Message) but not the feed's keys. The log is one Tab stop and
  scrolls with the keys of a scroll region. A conversation does not load
  earlier messages. An application that pages its history shows the earlier
  messages in a separate place.
- **Keys:**
  - **Tab, Shift+Tab:** the log is one Tab stop. After it come the controls
    inside messages, in page order, and then the jump control when it shows.
  - With focus on the log, **Up** and **Down** scroll by a line, **Page Up**,
    **Page Down**, **Space** and **Shift+Space** by a page, and **Home** and
    **End** to the oldest and the newest message. These are the keys of a
    scroll region.
  - **Enter, Space on the jump control:** go to the newest message and move
    focus to the log.
- **Behaviour:**
  - The conversation opens at the newest message.
  - The reader is at the newest when the end of the log is within
    `--armature-target-size` of the bottom of the view. While the reader is
    at the newest, a new message, a message that grows, or a change of the
    log's size keeps the newest in view. When the reader has scrolled back,
    the view stays where it is.
  - The application can send the log to the newest, such as after the
    reader sends a message. The log then follows again, wherever the reader
    was.
  - While the reader is away from the newest, a jump control shows at the
    bottom of the log. It counts the messages that arrived after the reader
    left the newest. Activating it goes to the newest, hides the control and
    moves focus to the log. Scrolling back to the newest also hides it and
    resets the count.
  - Every move is instant, never animated. Nothing moves or loads on a
    timer.
  - Until the first message arrives, the log shows "Nothing has been said
    yet." It never shows as a blank box.
- **Semantics:**
  - A log named by the application's label, and focusable. It is a polite
    live region, so a new message is announced. The messages it opens with
    are not.
  - The jump control is a button outside the log, named by its words. Its
    appearance and its count are not announced, because the log announces
    each new message.
- **Appearance:**
  - The log stacks messages in one column with `--armature-space-3` between
    them and `--armature-space-3` around them. It scrolls inside the height
    its container gives it, and is at most 60% of the viewport height. The
    focus ring is drawn inside the log.
  - The empty words are `--armature-muted`.
  - The jump control is a secondary button with the down-arrow icon, centred
    at the bottom of the log, `--armature-space-3` above its bottom edge. It
    casts the overlay shadow: no offset across, `--armature-space-1` down, a
    `--armature-space-3` blur, in `--armature-shadow`.
- **Words:** the label is required. "Nothing has been said yet." for the
  empty log. The jump control says "Jump to newest" when no new message has
  arrived, "1 new message" for one, and "N new messages" for more, with
  digits grouped. Each is a parameter.

### Composer

- **Pattern:** none in the APG. A labelled text area, where the reader
  writes their next message in a conversation, and a send button. It sits
  inside the application's form. Unlike a plain text area, Enter sends.
- **Keys:**
  - **Enter:** sends the message, as the send button would. So do
    **Ctrl+Enter** and **Cmd+Enter**.
  - **Shift+Enter, Alt+Enter:** start a new line.
  - While an input method is composing a character, Enter belongs to it
    and does not send.
  - When the message is empty or only spaces, or the send button is
    disabled, Enter does nothing: it neither sends nor starts a new line.
  - **Tab:** moves from the text area to the send button. The other keys
    are the text area's own.
- **Behaviour:**
  - The application owns the message and whether the send button is
    disabled, such as while a reply is on its way. A disabled send button
    keeps the reader's words in the box.
  - After the application has taken a message, it clears the composer. The
    box empties, and when focus was in the composer it returns to the box,
    so the reader can write the next message.
  - A message the application does not take, such as one it rejects with
    an error, stays in the box.
- **Semantics:** a multi-line text box named by its label and described by
  the hint, then any errors. The send button is a submit button named by
  its words.
- **Appearance:** the text area with its label, hint and errors as a text
  field draws them, then the send button, a primary button, at the inline
  end of a row `--armature-space-2` below.
- **Words:** the label is required. The hint is "Enter sends. Shift+Enter
  starts a new line." and the send button says "Send"; each is a parameter.

### Attachments

- **Pattern:** none in the APG. A named group that holds a list of files,
  each a list item. A file is not interactive; its link and its remove
  button are ordinary controls. It goes with a message in the message's
  note, or beside a form that sends files.
- **Keys:**
  - **Tab, Shift+Tab:** each file's link and remove button are Tab stops,
    in page order. The group and its items are not.
  - **Enter on a link:** opens the file. **Enter, Space on a remove
    button:** removes the file.
- **States:** the application owns each file's state.
  - **ready:** the file is there. Its name is a link when the application
    gives where it opens, and plain words otherwise.
  - **uploading:** the file is on its way. In place of the name it shows
    progress named "Uploading" and the file's name, such as "Uploading
    report.pdf", with the percentage, or a moving segment when the
    application does not know how much is done (see Progress).
  - **error:** the file did not arrive or cannot be used. Its name is plain
    words, and the application's words say what went wrong.
- **Behaviour:**
  - Each file shows its name, and its kind and size when the application
    gives them, as the application's words, such as "PDF" and "2.4 MB".
  - When the application handles removal, every file has a remove button.
    Removing a file is the application's, and it can be undone only by the
    application.
  - When a file leaves while focus is inside it, focus moves to the same
    control on the file that takes its place, or on the file before it when
    it was the last. When that file has no such control, such as a link on
    a file still uploading, focus moves to its first control. When no file
    is left, focus moves to the group.
  - With no files, the group shows "No files attached." It never shows as
    a blank box.
  - A long name wraps anywhere, so it never makes the list wider.
  - Nothing here is a live region. The application reports the outcome of
    an upload, such as with a toast, as for Progress.
- **Semantics:**
  - A group named by the application's label, focusable by script only.
    Inside it, a list of the files.
  - Each file reads in this order: its name or its progress, its kind, its
    size, its error, its remove button.
  - The remove button is named "Remove" and the file's name, such as
    "Remove report.pdf".
  - The icon is decorative.
- **Appearance:**
  - Files stack in one column with `--armature-space-2` between them.
  - A file is a row on `--armature-paper`, with a `--armature-border-width`
    border in `--armature-line`, `--armature-radius-panel` corners and
    `--armature-space-2` by `--armature-space-3` padding, at least
    `--armature-target-size` tall.
  - The row holds the file icon (an error has the circle-alert icon in
    `--armature-error-emphasis`), then the words, then the remove button as
    an icon button with the x icon, at the inline end. The icon and the
    button are `--armature-space-2` from the words.
  - The name is `--armature-text-base` in `--armature-ink`; a link is a
    link. The kind and the size follow on one line below it, in
    `--armature-text-small` and `--armature-muted`, `--armature-space-2`
    apart. An error's words are `--armature-text-small` in
    `--armature-error-emphasis`.
  - Uploading progress is the Progress appearance, filling the words'
    width.
  - "No files attached." is `--armature-muted`. The focus ring of the group
    is drawn around it.
- **Words:** the label is required. "Uploading %{name}" for the progress,
  "Remove %{name}" for the remove button and "No files attached." for the
  empty group, each a parameter. The name, kind, size and error words come
  from the application.

### Trace

- **Pattern:** the APG Disclosure (Show/Hide), twice over, on an ordered
  list. The trace shows the steps behind a reply, such as the tools an
  agent called and its reasoning, and is collapsed by default. A step with
  details is a disclosure of its own, collapsed by default. A trace is a
  stack of disclosures, so there are no arrow keys between steps.
- **Keys:**
  - **Tab:** the trace's button is one Tab stop. While it is open, Tab
    moves on to each step's button, and into a step's details while that
    step is open.
  - **Enter, Space:** show or hide the steps, or a step's details. Focus
    stays on the button.
- **States:** the application owns each step's state, and the words say it.
  A trace's steps are Step list steps, in the running, done and error
  states, with the same rows, icons and words.
  - **running:** the step is under way. A turning ring stands before the
    words, and stands still with reduced motion.
  - **done:** the step finished. The check icon.
  - **error:** the step failed. The circle-alert icon in
    `--armature-error-emphasis`.
  The state is never shown by colour, icon or motion alone. A trace marks no
  step as current.
- **Behaviour:**
  - The application owns whether the trace and each step are open, so a
    redraw never closes them. Hidden content takes no space and need not
    exist.
  - The application gives the trace's words, which can say how far it has
    got, such as "Worked through 3 steps" or "Searching invoices".
  - Steps stay in the order the application gives, oldest first. A step
    without details is plain words, not a button.
- **Semantics:**
  - The trace's button is named by its words, expanded or collapsed, and
    controls the steps: an ordered list.
  - Each step is a list item. It reads its title (a button with an expanded
    state when it has details), then its state words. A running step's state
    words are a polite status, so a step that starts is announced while the
    trace is open. The icons are decorative.
- **Appearance:**
  - The trace's button is the Collapsible's button. The steps follow below,
    indented to its words, with no surface of their own.
  - A step is a row at least `--armature-target-size` tall: the title, then
    the state at the inline end, `--armature-space-2` from it. A step's
    button is the Collapsible's button, at `--armature-weight-normal`. A
    step without details is indented to the words of a step's button.
  - The state is the icon, the icon size, then the state words,
    `--armature-space-control` apart, as for the Spinner. The words are
    `--armature-text-small` in `--armature-muted`; an error's words are
    `--armature-error-emphasis`.
  - A step's details follow below its row, indented to its words, in
    `--armature-text-small` and `--armature-ink`. A long word wraps
    anywhere.
- **Words:** the trace's words and each step's title are required. The state
  words are "Running", "Done" and "Failed", each a parameter. Every trace
  step has one of those three states; a trace has no steps without a state
  and no per-step words.

### Tree view

- **Pattern:** the APG Tree View, vertical, single-select or multi-select.
  Focus moves to each node (a roving Tab stop), not by active descendant.
- **Keys:**
  - **Tab, Shift+Tab:** the tree is one Tab stop. Tab lands on the selected
    node; in a multi-select tree, on the first selected node; else, or when
    that node is inside a collapsed parent, on the first node. Tab and
    Shift+Tab then leave the tree.
  - **Down, Up:** move focus to the next or previous visible node, without
    expanding or collapsing. They do not wrap.
  - **Right:** on a collapsed parent, expands it and keeps focus. On an
    expanded parent, moves focus to its first child. On an end node, does
    nothing.
  - **Left:** on an expanded parent, collapses it and keeps focus. On a child,
    collapsed or an end node, moves focus to its parent. On a top-level node
    that is collapsed or an end node, does nothing.
  - **Home, End:** move focus to the first node or the last visible node.
  - **\*:** expands every collapsed parent at the focused node's level under
    the same parent. Focus stays.
  - **A printable character:** moves focus to the next visible node whose
    words start with it, and wraps. Each press is one character on its own,
    as in the action menu; characters are not collected over time.
  - **Single-select. Enter, Space:** select the focused node. Selection does
    not follow focus.
  - **Multi-select. Space, Enter:** select or unselect the focused node, and
    keep the rest. **Shift+Down, Shift+Up:** move focus and select or
    unselect the node they reach. **Shift+Space:** select every visible node
    from the last node selected or unselected to the focused one. **Ctrl+A:**
    selects every visible node, or unselects them all when all are already
    selected. Selection never follows focus.
- **Behaviour:**
  - The application owns which parents are expanded and which nodes are
    selected, so a redraw keeps both and keeps focus on its node.
  - A click on a parent's chevron column, from the row's inline start to its
    words, expands or collapses it and does not move focus, except as the
    next item says. A click elsewhere on a node's row focuses it and selects
    it (single-select) or selects or unselects it (multi-select).
  - Collapsing a parent that holds focus inside it, by key or by click,
    moves focus to the parent.
    Collapsing keeps the selection of the nodes it hides.
  - **Children from the server:** a parent can have children not yet loaded.
    Expanding it marks it busy, the application loads the children, and they
    show under it. Focus stays on the parent throughout. A busy parent
    takes the keys as any expanded parent; Right does nothing until its
    children arrive.
  - An expanded parent with no children shows "Empty" below its words.
  - A tree with no nodes shows "No items" in place of the tree.
  - Disabled nodes are not part of the tree.
- **Semantics:**
  - A tree named by the application's label, multi-selectable when it is
    multi-select. Each node is a treeitem named by its words, with its level,
    its position and its set size, as the children can load later. A parent
    is expanded or collapsed and holds its children in a group; an end node
    has no expanded state.
  - Every node has a selected state, true or false, in both modes. The
    selected state, not a checked state, carries selection in a
    multi-select tree too.
  - A busy parent is busy and described by "Loading". An empty expanded
    parent is described by "Empty".
- **Appearance:**
  - Each node is a row at least `--armature-target-size` tall with
    `--armature-space-1` above and below its `--armature-ink` words at
    `--armature-text-base`.
  - Rows are full width (Stacey's decision, 2026-12-08). Every row spans
    the tree from its inline edge, at every level. Only a row's contents
    indent: by `--armature-space-4` for each level below the top. So the
    selected surface, the bar, hover and the focus ring start at the tree's
    inline edge.
  - A parent has a chevron that points to the inline end when collapsed and
    down when expanded, at `--armature-text-small` square in
    `--armature-muted`; it points the other way in a right-to-left page. The
    chevron's column starts `--armature-space-2` after the row's inline
    start and its indent, and the words start `--armature-space-2` after
    it. An end node keeps the chevron's space empty, so words at one level
    line up. A busy parent
    shows the spinner, `--armature-text-small` across, in the chevron's
    place.
  - A selected node has the `--armature-selected` surface and an
    `--armature-accent` bar `--armature-cue-width` wide at its inline start,
    as a selected list row does. Hover shows `--armature-hover`. The focus
    ring is drawn inside the row and covers the bar.
  - "Empty" is `--armature-muted` words at `--armature-text-small`, with
    `--armature-space-1` above and below, that line up with a child's words.
    "No items" is `--armature-muted` words.
- **Words:** "Loading", "Empty" and "No items", each a parameter. The tree's
  label is required. The node words come from the application.

### Treegrid

- **Pattern:** the APG Treegrid: a grid whose rows form a tree. Rows and
  cells both take focus, as APG's main model has it: on a row, the keys of
  "Tree view" move and expand; in a cell, the keys of the grid in
  "data_table and table_inspector" move. It is single-select, on rows.
- **Keys:**
  - **Tab, Shift+Tab:** the treegrid is one Tab stop. Tab lands on the row
    or cell focused last; else on the selected row; else, or when that row
    is inside a collapsed parent, on the first row. Tab and Shift+Tab then
    leave the treegrid.
  - **On a row. Down, Up:** move focus to the next or previous visible row.
    They do not wrap.
  - **On a row. Right:** on a collapsed parent row, expands it and keeps
    focus. On an expanded parent row or an end row, moves focus to the row's
    first cell.
  - **On a row. Left:** on an expanded parent row, collapses it and keeps
    focus. On a child row, collapsed or an end row, moves focus to its
    parent row. On a top-level row that is collapsed or an end row, does
    nothing.
  - **On a row. Home, End, Ctrl+Home, Ctrl+End:** move focus to the first
    row or the last visible row.
  - **In a cell:** the grid's keys. Left, Right, Up and Down move one cell
    and do not wrap; Up and Down pass over the rows a collapsed parent hides.
    Home and End move to the first or last cell in the row. Ctrl+Home moves
    to the first header cell, and Ctrl+End to the last cell of the last
    visible row. None of them changes the selection.
  - **In the first cell. Left:** moves focus to the cell's row.
  - **Enter, Space:** on a row or in a cell, select the row. On a sort
    header, sort, and focus stays on the header.
  - **Page Up, Page Down:** not used, as in the grid.
- **Behaviour:** as "Tree view" for expansion: the application owns which
  rows are expanded and which row is selected, so a redraw keeps both and
  keeps focus where it was; collapsing a parent with focus inside its
  descendants moves focus to the parent row; children can load from the
  server with the parent row busy; Right on a busy row does nothing until its
  children arrive. Selection does not follow focus, as in "Tree view" and
  unlike the selectable grid, so moving through the rows selects none of
  them. A click on a parent row's chevron column expands or collapses it
  and does not move focus, except that collapsing the parent that holds
  focus moves focus to the parent row. A click anywhere else in a row
  focuses the cell clicked and selects the row. A cell whose only content is
  one control gives focus to the control. Sorting orders the rows within
  each parent; children stay under their parent row.
- **Semantics:**
  - A treegrid named by the application's label, with row, rowheader,
    gridcell and columnheader. The first cell of each row is its row header
    and names the row.
  - Each row has its level, its position and its set size, as children can
    load later. A parent row is expanded or collapsed; an end row has no
    expanded state.
  - Every body row has a selected state, true or false, as in the grid. The
    sort direction is on the sorted header.
  - A busy row is busy and described by "Loading". An empty expanded row is
    described by "Empty".
- **Appearance:**
  - The grid's rows, cells, header and selected row, as in "data_table and
    table_inspector". The row's surface, its selected bar and a focused
    row's ring span the whole row, as a table row's do.
  - The indent sits in the first cell's contents. After the cell's padding,
    each level indents the contents by `--armature-space-4` more than its
    parent's. Then comes the chevron column of "Tree view",
    `--armature-text-small` square in `--armature-muted`, with the words
    `--armature-space-2` after it. A busy parent row shows the spinner,
    `--armature-text-small` across, in the chevron's place; an end row keeps
    the column empty, so words at one level line up.
  - "Empty" shows below the first cell's words, as `--armature-muted` words
    at `--armature-text-small` that line up with a child's words.
  - A focused row has the focus ring drawn inside the row; a focused cell,
    inside the cell.
- **Words:** "Loading", "Empty" and the grid's empty words, "No records to
  display.", each a parameter. The label is required.

### Split with a separator

- **Pattern:** the APG Window Splitter, a variable splitter between the two
  panes of `split`, side by side. It is optional: a split without one
  arranges its panes as before. The first pane, at the inline start, is the
  primary pane.
- **Value:** the primary pane's share of the split's inline size, a whole
  percentage between a minimum and a maximum, 20 and 80 unless the
  application sets them. The step is 5 unless the application sets it.
- **Keys:**
  - **Tab, Shift+Tab:** the separator is one Tab stop, between the panes'
    contents in Tab order.
  - **Left, Right:** move the separator one step in the arrow's direction,
    and stop at the minimum and the maximum. In a right-to-left page the
    primary pane is on the right, so Right makes it smaller.
  - **Home, End:** move the separator to the minimum or the maximum.
  - **Up, Down, Page Up, Page Down, Enter:** not used. Collapsing a pane is
    left out for now; Enter does nothing.
- **Pointer:** a drag on the separator moves it with the pointer, held
  between the minimum and the maximum. On release it settles on the nearest
  whole percentage. A drag does not move focus.
- **Behaviour:**
  - The application owns the position. The separator reports each settled
    position: after each key that moves it, and on release after a drag,
    not during one. The application keeps the position where it chooses,
    such as in the person's preferences or their session, and renders it
    back, so a redraw keeps the position and focus. A position the
    application does not keep returns to its default on the next visit.
  - When the split is narrower than two `--armature-layout-min-width` plus
    `--armature-space-4`, it stacks the panes, the primary pane first and
    the gap `--armature-space-4` between them. The separator is then hidden
    and not a Tab stop. As wide as that or wider, the panes are side by
    side.
- **Semantics:** a focusable separator with a vertical orientation, named by
  the application's label, with its value, minimum and maximum, and
  controlling the primary pane.
- **Appearance:**
  - The separator is a line `--armature-border-width` wide in
    `--armature-line`, centred in the split's `--armature-space-4` gap and
    as tall as the split. Its hit area is `--armature-target-size` wide,
    centred on the line, and shows the resize cursor.
  - On hover and during a drag the line is `--armature-cue-width` wide in
    `--armature-accent`. The focus ring is drawn around the hit area.
- **Words:** the label is required, such as "Resize the list". The
  application supplies it.

### table_frame, table_heading and table_detail

- **Pattern:** a native table with independently operable controls. The
  heading and frame also serve the grids below, which keep their own keys.
- **Keys:** arrows scroll the focused region. Tab and Shift+Tab visit links,
  buttons and fields in reading order. Enter follows links. Enter and Space
  activate sort and disclosure buttons. Fields keep their editing keys.
- **Behaviour:** sorting reports the column key. The application supplies
  order and expansion by record. Several records may be open at once.
  Toggling one leaves focus on its button and other open forms in place.
  The application may omit the disclosure and detail for a record.
- **Semantics:** a named scroll region and captioned table with column
  headings. Only the active heading exposes sort direction. Each disclosure
  reports expansion and names its target. A closed detail has no readable
  content or focusable controls. On the web it remains a hidden target.
- **Appearance:** table density, striping and sort arrows as in data_table.
  Row headings share body cell padding, height and borders. Detail spans
  the columns, wraps and stays within the visible width on horizontal scroll.
  A responsive column hides its heading and cells together.
- **Words:** “Sort by Name” for a column labelled “Name”. The caller supplies
  the caption, column labels, disclosure names and detail content.

### data_table and table_inspector

- **Pattern:** a grid when the table sorts or selects. Otherwise a plain
  table, whose scroll region is a Tab stop that the arrow keys scroll.
- **Keys (grid):**
  - **Tab:** the grid is one Tab stop. Tab lands on the cell focused last.
    Otherwise it lands on the first cell of the selected row, and otherwise on
    the first data cell.
  - **Arrow keys:** move one cell. They do not wrap.
  - **Home, End:** move to the first or last cell in the row.
  - **Ctrl+Home:** moves to the first header cell.
  - **Ctrl+End:** moves to the last data cell.
  - **Enter, Space:** on a sort header, sort, and focus stays on the header.
    On a body cell, select the row.
  - **Page Up, Page Down:** not used, because pagination pages.
- **Behaviour:** in a selectable grid, Up, Down, Ctrl+Home and Ctrl+End select
  the body row they reach. Left, Right, Home and End do not change the
  selection, and neither does moving into the header row. A cell whose only
  content is one control gives focus to the control. Toolbar and pagination
  controls are separate Tab stops.
- **Semantics:** grid, row, gridcell and columnheader. The selected state is on
  the row. The sort direction is on the sorted header.
- **Rows given a few at a time:** an application can give the rows as they
  change instead of the whole list each time, such as through a LiveView
  stream. The table then looks and behaves as it does with the whole list:
  the same keys, sorting, selection and focus, and the empty words in place
  of the table while it has no rows. The table never counts its rows; a
  count, such as the toolbar's, and the pages come from the application.
  This is a Phoenix-only mechanism: egui draws each frame from the
  application's data, so it has no counterpart there.

### pagination

- **Keys:** the per-page select, Previous and Next are separate Tab stops.
  Enter and Space activate Previous and Next.
- **Behaviour:** at the first or last page, the boundary button is disabled but
  stays focusable. Focus does not move when a button becomes disabled, and
  activating a disabled button does nothing.
- **Semantics:** a navigation region named by its label. The range is a polite
  live region.
- **Appearance:** a disabled button has a dashed border and muted text.
- **Words:**
  - Navigation label: "Table pages".
  - Buttons: "Previous", "Next".
  - Per-page label: "Records per page".
  - Range: "26–50 of 2,000", with digits grouped.

### table_toolbar

- **Keys:** the search field and its clear button are separate Tab stops.
- **Behaviour:** the clear button appears only when the search has text.
  Clearing returns focus to the empty search field. Changes report immediately
  by default. The caller can delay them until typing pauses for a specified
  number of milliseconds, supply a placeholder and limit input length.
  Both inspector templates pass these options through.
- **Semantics:** the search field is named by its label. The result count is
  a polite live region.
- **Words:** "Search records", "Clear search", "N results".

### toolbar

- **Pattern:** APG Toolbar. It is one Tab stop.
- **Keys:** Left and Right (Up and Down when vertical) move between controls
  and wrap. Home and End move to the first and last control. A disabled
  control is skipped. Keys typed into a text field, select or radio keep their
  own meaning.
- **Semantics:** toolbar, named by its label, with its orientation. A named
  group of controls is a group.

### icon_button

- **Pattern:** APG Button. Enter and Space activate it.
- **Semantics:** named by its label, which is also its tooltip. A toggle has a
  pressed state.
- **Appearance:** a pressed toggle has the `selected` surface, a
  `selected-cue` border and a bar along its lower edge.

### segmented_control

- **Pattern:** native radio group for one of a few short options. Tab and
  Shift+Tab visit the checked choice once. Right and Down select the next
  choice, Left and Up the previous one, wrapping at each end. Space selects
  the focused choice. Clicking anywhere on a segment selects it.
- **Semantics:** a named group of labelled radio choices. The caller
  supplies all words and the checked value. A disabled group retains the
  checked choice, accepts no input and leaves the tab order.
- **Appearance:** a rounded, recessed track with a control border and
  equal-width segments. Below 360 logical pixels, short labels give longer
  ones room. The selected pill has an inset border and on-accent text over
  the accent. Keyboard focus draws an outside ring. A disabled track has a
  dashed edge, muted labels and a paper surface on the selected pill.

### theme_switch

- **Pattern:** a radio group. It is one Tab stop, on the checked choice. The
  arrow keys move the choice and wrap.
- **Semantics:** a group named "Theme", with radio choices named by their
  words.
- **Words:** "Theme"; the choices "System", "Light" and "Dark".

### grouped_nav

- **Behaviour:** changing the select never navigates by itself. Navigation
  happens through an explicit "Go" button, or when the form is submitted with
  Enter. After navigating, focus stays on the control that submitted.
- **Words:** "Go"; the prompt "Choose a destination"; the hint "Choose a
  page, then Go."

### side_nav

- **Appearance:** the brand title wraps only between words. In the narrow
  rail the title steps down to three quarters of `--armature-text-brand`, so
  a one-word title fits; a single word still too long for the rail breaks
  rather than overflow it.

### Breadcrumb

- **Pattern:** the APG Breadcrumb: a navigation landmark that holds an
  ordered list of the pages above the current one, then the current page.
- **Keys:** each ancestor is a link and a Tab stop, in order. Enter follows
  it. The current page is not a link and not a Tab stop. No arrow keys.
- **Behaviour:** the application gives the trail, from the top page to the
  current one. A trail of one item shows only the current page. On a narrow
  screen the trail wraps onto more lines between items, and a long item's
  words wrap within it; no item is hidden or cut short, and the trail never
  scrolls sideways.
- **Semantics:** a navigation landmark named "Breadcrumb", holding an
  ordered list with one item per page. Each ancestor is a link named by its
  words. The current page is plain text with `aria-current="page"`. The
  separators are hidden from assistive technology, so a screen reader
  reads only the pages and the list's count.
- **Appearance:** one line of items at `--armature-text-base`, in Barlow
  400. Each ancestor is a link as the link atom draws it: `--armature-accent`
  words, underlined, at least `--armature-target-size` tall and as wide as
  its words, with no minimum width, so the gaps between items are equal on
  every pointer. The current page is `--armature-ink` words at
  `--armature-weight-emphasis`, not underlined.
  Between items, a chevron pointing toward the inline end, at
  `--armature-text-small` square in `--armature-muted`, with
  `--armature-space-1` on each side; it points the other way in a
  right-to-left page. No separator before the first item or after the last.
- **Words:** the landmark's name, "Breadcrumb", is a parameter. The item
  words come from the application.

### Skip links

- **Behaviour:** `app_shell`'s skip link moves focus to the page heading.
  The inspector templates' skip link moves focus to the inspector. Each is
  visible only while it has focus.
- **Words:** "Skip to main content"; "Skip to Record details", which follows
  the inspector title.

### badge

- **Pattern:** none. It is a non-interactive status label. Its tones match
  `notice`: neutral, success, warning and error. The words carry the meaning;
  the tone only supports them.
- **Names:** both libraries call it `status`.

### Tabs

- **Pattern:** APG Tabs, with manual activation.
- **Why manual activation:** in Roost, the one tab set in use, each graph
  group needs a round trip to the server to draw its charts. With automatic
  activation every arrow press would send an event and redraw charts the
  person is only passing over. The APG advises manual activation when a
  panel cannot show without a noticeable delay. The same rule holds in egui,
  so both libraries behave alike.
- **Keys:**
  - **Tab:** the tab list is one Tab stop and Tab lands on the selected tab.
    Tab from the tab list moves into the panel. Shift+Tab from the panel
    returns to the selected tab.
  - **Left, Right:** move focus to the previous or next tab and wrap. In a
    vertical tab list, Up and Down do this instead.
  - **Home, End:** move focus to the first or last tab.
  - **Enter, Space:** select the focused tab and show its panel.
- **Behaviour:** the application owns the selected tab. Moving focus does
  not select. Only the selected tab's panel shows. Focus stays on a tab when
  it is selected, and across a redraw.
- **Semantics:** a tablist named by the application's label, with its
  orientation; tabs with a selected state; the selected tab controls its
  panel, a tabpanel named by that tab. An unselected tab's panel need not
  exist; where a library renders it, it is hidden and empty, and its tab may
  control it. The panel is focusable, so the keyboard reaches a panel that
  holds no control.
- **Appearance:** the tabs sit in a row above the panel, on a line that
  spans the row. A tab is at least `--armature-target-size` tall. The
  selected tab has ink words and a `--armature-cue-width` bar in
  `--armature-selected-cue` along its lower edge; the others have muted
  words. A vertical tab list stands at the panel's inline start, with the
  bar along the selected tab's inline-end edge.
- **Words:** none by default. The tab list's label is required.

### Progress

- **Pattern:** the progressbar role, on the native progress element. Not
  focusable; no keys.
- **Behaviour:** determinate progress shows how much of a known amount is
  done; indeterminate progress shows that work goes on with no known end.
  The application owns the value. Progress is not a live region: the
  application reports the outcome, such as with a notice or a toast.
- **Semantics:** a progressbar named by its visible label. Determinate: its
  value, minimum and maximum, and the value words as its value text.
  Indeterminate: no value.
- **Appearance:** the label above a bar the full width of its container,
  `--armature-space-2` tall, with `--armature-radius-small` corners. The
  track is `--armature-recessed` with a `--armature-control-border` border;
  the done part fills from the inline start in `--armature-accent`.
  Determinate progress shows its value words at the inline end of the label
  row. Indeterminate progress moves a short accent segment along the track;
  with reduced motion the segment stands still at the inline start.
- **Words:** determinate value words default to the rounded percentage, such
  as "40%". The application can give its own, such as "3 of 8 files". The
  label is required.

### Meter

- **Pattern:** the meter role, on the native meter element: a value in a
  known range, such as disk use or a score. It is not progress: nothing is
  under way and it does not move on its own. Not focusable; no keys.
- **Behaviour:** the application owns the value, the minimum and the
  maximum, 0 and 100 unless it sets them, and optionally a low and a high
  threshold and an optimum. A meter is not a live region: a change of value
  is not announced.
- **Tones:** with no thresholds and no optimum, the meter is neutral.
  Otherwise its tone follows HTML's meter element: the thresholds divide
  the range into a low, a middle and a high region. The region that holds
  the optimum is good, the region next to it is fair, and the region
  furthest from it is poor. The tone is never the only cue: the value words
  say what the colour says, such as "18 GB free, low".
- **Semantics:** a meter named by its visible label, with its value, minimum
  and maximum, and the value words as its value text.
- **Appearance:** the label above a bar the full width of its container,
  `--armature-space-2` tall with fully round ends and no border, so it does
  not look like progress. The track is `--armature-line`. The fill runs from
  the inline start to the value: `--armature-ink` when neutral,
  `--armature-success-emphasis` when good, `--armature-warning-emphasis`
  when fair and `--armature-error-emphasis` when poor. The value words sit
  at the inline end of the label row, in tabular figures. Nothing moves.
- **Words:** the value words default to the rounded percentage of the
  range, such as "72%". The application can give its own. The label is
  required.

### Spinner and busy button

- **Pattern:** none in the APG. A spinner is a polite status; a busy button
  follows the button pattern with its busy and disabled states.
- **Spinner:**
  - Not focusable; no keys.
  - **Semantics:** a polite status named "Loading", in words hidden visually
    unless the application shows them.
  - **Appearance:** a ring the icon size, `--armature-text-large`, across,
    in the current text colour, with a gap, turning once every second. With
    reduced motion it stands still.
- **Busy button:**
  - **Keys:** it stays a Tab stop and keeps focus. Enter, Space and a click
    do nothing while it is busy, and it does not submit its form.
  - **Behaviour:** the application sets busy while the action it started
    runs, and clears it when the action ends; focus stays on the button
    throughout. The button keeps its width and height.
  - **Semantics:** the button keeps its name, its words, and is busy and
    disabled. The busy state is not announced by itself; the application
    reports the outcome.
  - **Appearance:** a spinner in the centre of the button, over its words,
    which are hidden visually but keep their space. The button keeps its
    variant's colours and has the disabled cursor.
  - **Phoenix:** the application sets `busy`. LiveView's wait for the reply
    to an event does not make a button busy, so a quick action shows no
    spinner. A submit needs no `phx-disable-with`: LiveView disables a
    submitting form's buttons until the reply.
- **Words:** "Loading" for the spinner. The busy button adds none.

### Collapsible

- **Pattern:** APG Disclosure (Show/Hide). An accordion is a stack of these,
  with no arrow keys between them.
- **Keys:**
  - **Tab:** the disclosure button is one Tab stop. While open, Tab moves on
    into the content.
  - **Enter, Space:** show or hide the content. Focus stays on the button.
- **Behaviour:** the application owns whether the content shows, so a
  redraw never closes it. Hidden content takes no space and need not exist.
- **Semantics:** a button named by its words, expanded or collapsed, that
  controls its content region.
- **Appearance:** the button spans the row and is at least
  `--armature-target-size` tall, with `--armature-ink` words at
  `--armature-weight-emphasis` and a chevron at its inline start that points
  to the inline end when collapsed and down when expanded. Hover shows the
  `--armature-hover` surface. No open or close motion. The content follows
  below, indented to the words.
- **Words:** none by default. The button's words are required.

### Action menu

- **Pattern:** APG Menu Button.
- **Keys:**
  - **Enter, Space, Down on the trigger:** open the menu and focus the first
    item.
  - **Up on the trigger:** opens the menu and focuses the last item.
  - **Up, Down:** move between items and wrap.
  - **Home, End:** move to the first or last item.
  - **A printable character:** moves to the next item that starts with it.
  - **Enter, Space:** activate the focused item.
  - **Escape:** closes the menu and returns focus to the trigger.
  - **Tab:** closes the menu and moves on.
- **Behaviour:** a click outside the menu closes it. Activating an item closes
  the menu and returns focus to the trigger before the item's action runs. A
  disabled item stays focusable, does nothing and leaves the menu open. An
  item can take the error tone for a destructive action. Separators can divide
  the items into groups, and a group can have a name.
- **Semantics:** menu and menuitem. The menu is named by its trigger. The
  trigger has a popup and an expanded state. An icon trigger is named by the
  application's label. A text trigger is named by its visible words alone, so
  the accessible name matches the visible label (WCAG 2.5.3); it takes no
  separate label.
- **Appearance:** a disabled item's words are muted.

### Dialog

- **Pattern:** APG Dialog (Modal). It shares its mechanics with the
  confirmation dialog.
- **Keys:**
  - **Tab, Shift+Tab:** move between the controls and wrap inside the dialog.
  - **Escape:** closes the dialog, as the Close button does.
  - **Enter, Space:** activate the focused control.
- **Behaviour:** the application owns whether the dialog is open. When it
  opens, focus goes to the element the application names, else to the first
  focusable element after the title bar, else to the Close button. The rest
  of the page does not take focus or input while the dialog is open. When the
  dialog closes, focus returns to the element that opened it; if that element
  is gone, focus goes to an element the application names. The dialog stays
  open across a redraw.
- **Semantics:** dialog, modal, named by its title.
- **Appearance:** a panel centred over a dimmed page, with the confirmation
  dialog's surface. A title bar holds the title and, at its inline end, the
  Close button as an icon button. The content follows, then any actions,
  aligned to the inline end.
- **Words:** "Close".

### Sheet

- **Pattern:** a dialog anchored to the inline-end edge. The modal sheet
  follows APG Dialog (Modal) with the dialog's keys and behaviour. The
  non-modal sheet is a non-modal dialog.
- **Why there is a non-modal sheet:** Bedrock's photo panel, the one sheet
  in use, shows details of the selected photo while the photos stay usable
  beside it, so a person can select another photo without closing the
  panel. A modal sheet would block that.
- **Keys:**
  - **Modal:** as Dialog. Tab and Shift+Tab wrap inside the sheet; Escape
    closes it.
  - **Non-modal:** Tab and Shift+Tab move through the sheet in the page's
    order, without wrapping. Escape closes the sheet while focus is in it.
- **Behaviour:**
  - **Modal:** as Dialog, including initial focus, the inert page and the
    return of focus.
  - **Non-modal:** opening does not move focus, and the page stays usable.
    A new selection in the page changes what the sheet shows. When the sheet
    closes while focus is in it, focus returns to the element that had it
    when the sheet opened, or to an element the application names if that
    element is gone. When focus is elsewhere, closing leaves it there.
- **Semantics:** dialog, named by its title. The modal sheet is modal.
- **Appearance:** the full height of the viewport at the inline-end edge,
  `--armature-search-width` times two wide and never wider than the
  viewport, on the paper surface with a line border on its inline-start
  side. The title bar with the Close button stays at the top while the
  content scrolls. A modal sheet dims the page behind it; a non-modal sheet
  does not.
- **Words:** "Close".

### Confirmation dialog

- **Pattern:** APG Alert Dialog. It is modal.
- **Keys:**
  - **Tab, Shift+Tab:** move between the controls and wrap inside the dialog.
  - **Escape:** cancels.
  - **Enter, Space:** activate the focused button.
- **Behaviour:** when the dialog opens, focus goes to Cancel, the least
  destructive action. Cancel comes before Confirm. The rest of the page does
  not take focus or input while the dialog is open. When the dialog closes,
  focus returns to the element that opened it. If that element is gone, as
  after a removal, focus goes to an element the application names. Confirm
  can take the error tone.
- **Semantics:** alertdialog, named by its title and described by its
  explanation.
- **Words:** "Cancel". The confirm button's words name the action, such as
  "Remove".

### Timestamp

- **Pattern:** none in the APG. A timestamp is a moment in words, with the
  exact moment for machines. It is not interactive and has no keys.
- **Forms:** the application chooses one. Each shows the moment in UTC; a
  moment without a zone is taken as UTC.
  - **date:** the day, such as "September 26, 2026".
  - **datetime:** the day and the minute, such as "September 26, 2026,
    14:05 UTC". This is the default.
  - **precise:** the day and the second, such as "September 26, 2026,
    14:05:09 UTC".
  - **relative:** how long ago or how far ahead, such as "5 minutes ago" or
    "in 3 hours", then the exact moment in one of the forms above, in
    parentheses: "5 minutes ago (September 26, 2026, 14:05 UTC)". A day
    without a time has no relative form.
  - **the application's own words**, in place of any form, such as a
    shorter form or a translation the forms cannot give. The exact moment
    still goes to machines.
- **Behaviour:**
  - The relative words count whole units from the moment the application
    gives as now, and drop any part unit: less than a minute either way is
    "just now"; less than an hour is minutes; less than a day is hours;
    after that, days.
  - The relative words stay current on their own while they show. They
    change within a second of the next whole unit passing, with no redraw
    from the application.
  - The exact moment always shows in words beside the relative words, so
    every reader has it. It never rests on hover, a tooltip or a `title`.
  - A label can come before the words, such as "Observed September 26,
    2026, 14:05 UTC".
  - With no moment, the timestamp shows its missing words, "Not recorded".
    The label does not show then.
  - Recorded words that are not a moment, such as a malformed value from
    stored evidence, show as they were recorded.
- **Semantics:**
  - The words are a machine-readable time whose value is the exact moment:
    an ISO 8601 date and time in UTC, or a date for a day.
  - The missing words and recorded words that are not a moment are plain
    words, not a time.
  - A timestamp is never a live region. Relative words that change are not
    announced.
- **Appearance:**
  - It takes the size and colour of the words around it, with tabular
    figures.
  - The exact moment after relative words, and the missing words, are
    `--armature-muted`.
- **Words:** "just now", "%{amount} ago", "in %{amount}", "1 minute",
  "%{count} minutes", "1 hour", "%{count} hours", "1 day", "%{count} days",
  "UTC", the month names "January" to "December", and "Not recorded", each a
  parameter. The label comes from the application.

### Identifier

- **Pattern:** none in the APG for the identifier. Its copy button is the
  APG Button.
- **Keys:**
  - Without copy, the identifier is not a Tab stop and has no keys.
  - With copy, the copy button is one Tab stop. **Enter, Space:** copy.
    Focus stays on the button.
- **Behaviour:**
  - An identifier is a technical value shown exactly as it is, such as a
    record ID, a commit SHA, a digest or an address. It wraps anywhere, so
    it never makes its container wider.
  - Copy is off by default. With copy on, a copy button follows the
    identifier, and activating it writes the identifier's exact text to the
    clipboard.
  - After a copy, "Copied" shows after the button. When the clipboard is
    unavailable or refuses, the failure words show instead, "Could not
    copy. Select the text to copy it.", and the identifier's text is
    selected, so a person can copy it another way.
  - The words clear 4 seconds after they show, or when the next copy
    replaces them. A redraw from the application does not clear them.
- **Semantics:**
  - The identifier is code.
  - The copy button is named "Copy" and what it copies, in the
    application's words, such as "Copy commit SHA". Its icon is
    decorative.
  - The words after the button are a polite status, empty until a copy, so
    each outcome is announced.
- **Appearance:**
  - The identifier is `--armature-font-mono`, at the size and in the
    colour of the words around it.
  - The copy button is the icon button with the copy icon,
    `--armature-space-1` after the identifier and centred on it. The
    identifier wraps beside the button, never under it.
  - "Copied" is `--armature-text-small` in `--armature-muted`,
    `--armature-space-1` after the button. The failure words are
    `--armature-text-small` in `--armature-error-emphasis`.
- **Words:** "Copy %{label}" for the button, where the label is what the
  identifier is, "Copied", and "Could not copy. Select the text to copy
  it.", each a parameter. The label is required when copy is on.

### Step list

- **Pattern:** none in the APG. A step list shows the stages of a piece of
  work, or of a flow a person moves through, each with its state in words.
  It is not interactive and has no keys. A Trace's steps are a step list's
  steps.
- **States:** the application owns each step's state, and the words say
  it.
  - **waiting:** not started. No icon.
  - **current:** the step the reader is on, in a flow they move through.
    No icon; the title is emphasised.
  - **running:** under way. A turning ring stands before the words, and
    stands still with reduced motion.
  - **done:** finished. The check icon.
  - **error:** failed. The circle-alert icon in `--armature-error-emphasis`.
  The state is never shown by colour, icon, weight or motion alone.
- **Steps with no state:** a step can have no state, for a list that is
  only ordered stages. It shows no state words and no icon, and keeps no
  space for them: its title runs to the inline end. It is never the current
  step.
- **A step's own words:** a step can say its state in its own words, such as
  "Waiting for attention" or "Not yet verified", in place of the list's
  word for that state. Its state still sets the icon, the emphasis, the
  colour, the current step and the polite status; only the words change.
  Words need a state: a step with no state has no state words.
- **Behaviour:**
  - Steps stay in the order the application gives.
  - A step can have a detail, such as what it is waiting for or why it
    failed.
  - Numbers are optional. When shown, they count from 1 in order.
  - A long title or detail wraps anywhere.
- **Semantics:**
  - An ordered list named by the application's label. Each step is a list
    item that reads its number, its title, its state words, then its
    detail.
  - The current step is the step whose state is current, or else the first
    running step. It is marked as the current step (`aria-current="step"`).
  - A running step's state words are a polite status, so a step that
    starts is announced. Nothing else in a step list is a live region.
  - The icons are decorative.
- **Appearance:**
  - A step list has no surface of its own.
  - A step is a row at least `--armature-target-size` tall: the number,
    the title, then the state at the inline end, each `--armature-space-2`
    from the next.
  - The number is `--armature-text-control` in `--armature-muted` with
    tabular figures, at the end of a column `--armature-text-large` wide.
  - The title is `--armature-text-control` in `--armature-ink`. A current
    step's title is `--armature-weight-emphasis`.
  - The state is the icon, the icon size, then the state words,
    `--armature-space-control` apart, as for the Spinner. A waiting or
    current step keeps the icon's space empty, so the words line up. The
    words are `--armature-text-small` in `--armature-muted`; a current
    step's are `--armature-ink`, and an error's are
    `--armature-error-emphasis`.
  - The detail follows below the row, indented to the title, in
    `--armature-text-small` and `--armature-muted`.
- **Words:** "Not started", "Current", "Running", "Done" and "Failed", each
  a parameter, and each replaceable for one step by that step's own words.
  The label and each step's title are required.

### Drop zone

- **Pattern:** none in the APG. A drop zone is a named group where a
  person drops files, with a "Choose files" control for everyone who does
  not drag. The control is the native file input, so the keyboard path is
  the platform's own.
- **Keys:**
  - **Tab, Shift+Tab:** the "Choose files" control is one Tab stop. The
    zone itself is not a Tab stop.
  - **Enter, Space on "Choose files":** opens the system's file chooser.
  - Dropping is for a pointer only. Everything a drop does, the control
    also does.
- **States:**
  - **rest:** the zone waits for files.
  - **drag over:** files are dragged over the zone. It shows that a drop
    here adds them. The state ends when the files leave the zone, are
    dropped, or the drag is cancelled.
- **Behaviour:**
  - Files dropped anywhere on the zone are added as if they were chosen.
    A drop of something that is not files does nothing.
  - Which files are accepted, how many, and how large, is the
    application's. The application says so in the hint, such as "PDF or
    image, up to 10 MB", and reports a refusal in the errors.
  - The zone does not list the files. Pair it with Attachments, which
    shows each file as it uploads, with its progress, errors and remove
    button.
  - Nothing here is a live region. Attachments shows the files, and the
    application reports the outcome of an upload.
- **Semantics:**
  - A group named by its title and described by its hint and errors.
  - The control is a file input named "Choose files" and described by the
    hint and errors. It is invalid while errors show.
  - The upload icon is decorative.
- **Appearance:**
  - The zone is `--armature-canvas` with a `--armature-border-width`
    dashed border in `--armature-line`, `--armature-radius-panel` corners
    and `--armature-space-6` padding. Its contents are centred in a column
    `--armature-space-2` apart: the upload icon in `--armature-muted`, the
    title in the field label's style, "or" in `--armature-muted`, and the
    control.
  - The control looks like the secondary button. The file input inside it
    is hidden visually, and its focus ring is drawn around the control.
  - While files are dragged over it, the zone is `--armature-selected`
    with a solid border in `--armature-selected-cue`, so the state does not
    rest on colour.
  - The hint and errors sit below the control, as in every field.
- **Words:** the title (default "Drop files here"), "or" and "Choose
  files", each a parameter. The hint and errors come from the application.

### Reorderable list

- **Pattern:** none. The APG has no drag-and-drop pattern, so this one is
  Armature's own. Each item's move button is the APG Button as a toggle:
  pressed while its item is picked up. The keys follow the common
  practice of picking up, moving with the arrow keys and dropping.
- **Keys:**
  - **Tab, Shift+Tab:** each item's move button is a Tab stop, in the
    list's order, and so is anything inside an item. The list is not.
  - **Space, Enter on a move button:** picks its item up. On the button of
    the item that is picked up: drops it where it is.
  - While an item is picked up:
    - **Up, Down:** move it one place up or down. At the top or the bottom
      it stays where it is.
    - **Home, End:** move it to the top or the bottom.
    - **Escape:** cancels. The item goes back where it was picked up.
    - Focus stays on its move button. When focus leaves the button, the
      move is cancelled as with Escape.
- **Pointer:**
  - A drag starts only on a move button. While it drags, the item moves to
    the place under the pointer. Releasing drops it there. A drag the
    system cancels, or Escape during a drag, puts the item back.
  - A click on a move button with no drag picks the item up or drops it, as
    Space and Enter do.
  - While an item is picked up, a press anywhere but its move button puts
    it back, as Escape does.
- **Behaviour:**
  - The application owns the order. A drop where the item started sends
    nothing. Any other drop sends the application the item and its new
    position, counted from 1. The application then draws the list in the
    order it keeps, and that order is the truth: when it refuses the move,
    the item goes back, and the application says why, such as with a
    toast.
  - When the application redraws the list while an item is picked up, the
    item stays picked up, at the place the redraw gives it. Escape returns
    it there.
  - Every pick-up, move, drop and cancel is announced in a polite status,
    hidden visually, with the item's label, its position and the number of
    items, such as "Moved Invoices to position 3 of 7."
  - A visible hint above the list says how to move an item with the keys.
- **Semantics:**
  - A list named by the application's label and described by the hint.
    Each item is a list item.
  - Each move button is named "Move" and the item's label, such as "Move
    Invoices", has its pressed state, and is described by the hint. Its
    icon is decorative.
- **Appearance:**
  - The items stand one per row, `--armature-space-2` apart. Each is
    `--armature-paper` with a `--armature-border-width` border in
    `--armature-line`, `--armature-radius-panel` corners and
    `--armature-space-2` padding, with its move button at the inline start
    and the application's content after it.
  - The move button is the icon button with the grip-vertical icon. Under
    a pointer it shows that it can be grabbed, and while it drags, that it
    is grabbed.
  - The picked-up item is `--armature-selected` in a
    `--armature-selected-cue` border, and its move button is pressed, so
    the state does not rest on colour.
  - The hint is `--armature-text-small` in `--armature-muted`.
- **Words:** each a parameter, where %{label} is the item's label,
  %{position} its position and %{count} the number of items:
  - "Move %{label}" for the move button.
  - The hint: "To move an item, press Space or Enter on its move button,
    use the Up and Down arrow keys, then press Space or Enter to drop it.
    Escape puts it back."
  - "Picked up %{label}. Position %{position} of %{count}."
  - "Moved %{label} to position %{position} of %{count}."
  - "Dropped %{label} at position %{position} of %{count}."
  - "Cancelled. %{label} is back at position %{position} of %{count}."
  - The list's label and each item's label are required.
