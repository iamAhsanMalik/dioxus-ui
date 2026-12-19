The DatePicker component is used to display a date input and a Calendar popover, allowing users to enter or select a date value.

> Built on the headless `dioxus_primitives::DatePicker` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add date_picker`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::date_picker::{DatePicker, DateRangePicker};
```

## Component Structure

```rust
DatePicker {
    // The currently selected date in the date picker (if any).
    selected_date,
    on_value_change: move |v: Option<Date>| {
        // This callback is triggered when a date is selected in the
        // calendar or the user entered it from the keyboard.
        // The date parameter contains the selected date.
    },
    // Optional number of pre-composed calendar months to show in the popover.
    month_count: 1,
    // Optional placeholder formatters for the input fields.
    on_format_day_placeholder: || "D",
    on_format_month_placeholder: || "M",
    on_format_year_placeholder: || "Y",
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `DatePicker` | `DatePickerProps` | `DatePicker` sub-component. |
| `DateRangePicker` | `DateRangePickerProps` | `DateRangePicker` sub-component. |

## Props & API Reference

### `DatePicker`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `on_value_change` | `Callback<Option<Date>>` | `default` | Callback when value changes |
| `selected_date` | `ReadSignal<Option<Date>>` | `default` | The selected date |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the date picker is disabled |
| `read_only` | `ReadSignal<bool>` | `false` | Whether the date picker is enable user input |
| `min_date` | `Date` | `fixed_date(1925, Month::January, 1)` | Lower limit of the range of available dates |
| `max_date` | `Date` | `fixed_date(2050, Month::December, 31)` | Upper limit of the range of available dates |
| `on_format_day_placeholder` | `Callback<(), String>` | `Callback::new(\|_\| "D".to_string())` | Callback when display day placeholder |
| `on_format_month_placeholder` | `Callback<(), String>` | `Callback::new(\|_\| "M".to_string())` | Callback when display month placeholder |
| `on_format_year_placeholder` | `Callback<(), String>` | `Callback::new(\|_\| "Y".to_string())` | Callback when display year placeholder |
| `month_count` | `u8` | `1` | Specify how many months are visible at once |
| `disabled_ranges` | `ReadSignal<Vec<DateRange>>` | `default` | Unavailable dates |
| `roving_loop` | `ReadSignal<bool>` | `false` | Whether focus should loop around when reaching the end. |

### `DateRangePicker`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `on_range_change` | `Callback<Option<DateRange>>` | `default` | Callback when value changes |
| `selected_range` | `ReadSignal<Option<DateRange>>` | `default` | The selected date |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the date picker is disabled |
| `read_only` | `ReadSignal<bool>` | `false` | Whether the date picker is enable user input |
| `min_date` | `Date` | `fixed_date(1925, Month::January, 1)` | Lower limit of the range of available dates |
| `max_date` | `Date` | `fixed_date(2050, Month::December, 31)` | Upper limit of the range of available dates |
| `on_format_day_placeholder` | `Callback<(), String>` | `Callback::new(\|_\| "D".to_string())` | Callback when display day placeholder |
| `on_format_month_placeholder` | `Callback<(), String>` | `Callback::new(\|_\| "M".to_string())` | Callback when display month placeholder |
| `on_format_year_placeholder` | `Callback<(), String>` | `Callback::new(\|_\| "Y".to_string())` | Callback when display year placeholder |
| `month_count` | `u8` | `1` | Specify how many months are visible at once |
| `disabled_ranges` | `ReadSignal<Vec<DateRange>>` | `default` | Unavailable dates |
| `roving_loop` | `ReadSignal<bool>` | `false` | Whether focus should loop around when reaching the end. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="spinbutton"`
- **ARIA Attributes:** `aria-hidden`, `aria-label`, `aria-labelledby`, `aria-valuemax`, `aria-valuemin`, `aria-valuenow`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |
| `Delete / Backspace` | Removes the active tag/item or clears the current slot. |

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::DatePicker`.
