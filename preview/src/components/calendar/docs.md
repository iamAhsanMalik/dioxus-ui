The Calendar component is used to display a calendar interface, allowing users to select dates. It provides a grid layout of days for a specific month and year.

> Built on the headless `dioxus_primitives::Calendar` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add calendar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Calendar;
```

## Component Structure

```rust
Calendar::Root {
    // The currently selected date in the calendar (if any).
    selected_date,
    on_date_change: |date: Option<CalendarDate>| {
        // This callback is triggered when a date is selected in the calendar.
        // The date parameter contains the selected date.
    },
    // The current view date of the calendar, which determines the month and year displayed.
    view_date,
    on_view_change: |date: CalendarDate| {
        // This callback is triggered when the view date changes.
        // The date parameter contains the new view date.
    },
    // Optional number of pre-composed month views to render.
    month_count: 1,
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Calendar::Root` | `CalendarProps` | `Calendar::Root` sub-component. |
| `Calendar::Range` | `RangeCalendarProps` | `Calendar::Range` sub-component. |

## Props & API Reference

### `Calendar::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `selected_date` | `ReadSignal<Option<Date>>` | `default` | The selected date |
| `on_date_change` | `Callback<Option<Date>>` | `default` | Callback when selected date changes |
| `on_format_weekday` | `Callback<Weekday, String>` | `Callback::new(\|weekday: Weekday\| weekday_abbreviation(weekday).to_string())` | Callback when display weekday |
| `on_format_month` | `Callback<Month, String>` | `Callback::new(\|month: Month\| month.to_string())` | Callback when display month |
| `view_date` | `ReadSignal<Date>` | `UtcDateTime::now().date()` | The month being viewed |
| `today` | `Date` | `UtcDateTime::now().date()` | The current date (used for highlighting today) |
| `on_view_change` | `Callback<Date>` | `default` | Callback when view date changes |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the calendar is disabled |
| `first_day_of_week` | `Weekday` | `Weekday::Sunday` | First day of the week |
| `min_date` | `Date` | `fixed_date(1925, Month::January, 1)` | Lower limit of the range of available dates |
| `max_date` | `Date` | `fixed_date(2050, Month::December, 31)` | Upper limit of the range of available dates |
| `month_count` | `u8` | `1` | Specify how many months are visible at once |
| `disabled_ranges` | `ReadSignal<Vec<Calendar::DateRange>>` | `default` | Unavailable dates |

### `Calendar::Range`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `selected_range` | `ReadSignal<Option<Calendar::DateRange>>` | `default` | The selected range |
| `on_range_change` | `Callback<Option<Calendar::DateRange>>` | `default` | Callback when selected date range changes |
| `on_format_weekday` | `Callback<Weekday, String>` | `Callback::new(\|weekday: Weekday\| weekday_abbreviation(weekday).to_string())` | Callback when display weekday |
| `on_format_month` | `Callback<Month, String>` | `Callback::new(\|month: Month\| month.to_string())` | Callback when display month |
| `view_date` | `ReadSignal<Date>` | `UtcDateTime::now().date()` | The month being viewed |
| `today` | `Date` | `UtcDateTime::now().date()` | The current date (used for highlighting today) |
| `on_view_change` | `Callback<Date>` | `default` | Callback when view date changes |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the calendar is disabled |
| `first_day_of_week` | `Weekday` | `Weekday::Sunday` | First day of the week |
| `min_date` | `Date` | `fixed_date(1925, Month::January, 1)` | Lower limit of the range of available dates |
| `max_date` | `Date` | `fixed_date(2050, Month::December, 31)` | Upper limit of the range of available dates |
| `month_count` | `u8` | `1` | Specify how many months are visible at once |
| `disabled_ranges` | `ReadSignal<Vec<Calendar::DateRange>>` | `default` | Unavailable dates |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-month` | State or structural hook `data-month` applied by the primitive. |
| `data-selected` | Present when the item, tab, option, or row is selected. |
| `data-selection-between` | State or structural hook `data-selection-between` applied by the primitive. |
| `data-selection-end` | State or structural hook `data-selection-end` applied by the primitive. |
| `data-selection-start` | State or structural hook `data-selection-start` applied by the primitive. |
| `data-today` | State or structural hook `data-today` applied by the primitive. |
| `data-unavailable` | State or structural hook `data-unavailable` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="application"`, `role="grid"`, `role="heading"`, `role="row"`
- **ARIA Attributes:** `aria-hidden`, `aria-label`

| Key | Action |
| :--- | :--- |
| `Escape` | Closes open popups/dialogs, cancels active edits, and restores trigger focus. |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Calendar`.
