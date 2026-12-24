TimeField provides accessible Hour, Minute, Second, and AM/PM spinbutton segments with keyboard arrow controls.

> Built on the headless `dioxus_primitives::TimeField` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add time_field`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::TimeField;
use dioxus_components::time_field::TimeSegmentKind;
```

## Component Structure

```rust
TimeField::Root {
    TimeField::Segment { kind: TimeSegmentKind::Hour }
    TimeField::Separator {}
    TimeField::Segment { kind: TimeSegmentKind::Minute }
    TimeField::Period {}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `TimeField::Root` | `dioxus_primitives::TimeField::RootProps` | `TimeField::Root` sub-component. |
| `TimeField::Segment` | `dioxus_primitives::TimeField::SegmentProps` | `TimeField::Segment` sub-component. |
| `TimeField::Separator` | `dioxus_primitives::TimeField::SeparatorProps` | `TimeField::Separator` sub-component. |
| `TimeField::Period` | `dioxus_primitives::TimeField::PeriodProps` | `TimeField::Period` sub-component. |

## Props & API Reference

### `TimeField::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<Option<TimeValue>>` | `default` | Controlled time value. |
| `default_value` | `TimeValue` | `TimeValue::new(9, 0, 0)` | Initial time value when uncontrolled. Defaults to `09:00:00`. |
| `on_value_change` | `Callback<TimeValue>` | `default` | Callback invoked when any segment changes. |
| `hour_cycle_24` | `ReadSignal<bool>` | `true` | Use 24-hour display (`true`) or 12-hour AM/PM display (`false`). |
| `disabled` | `ReadSignal<bool>` | `default` | Disable editing. |
| `read_only` | `ReadSignal<bool>` | `default` | Make segments read-only. |
| `aria_label` | `String` | `"Time"` | Accessible label for the time field group. |

### `TimeField::Segment`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `kind` | `TimeSegmentKind` | `required` | Which component of `TimeValue` this segment controls. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `TimeSegmentKind` | `Hour`, `Minute`, `Second` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-readonly` | Present when the control is read-only. |
| `data-time-field-root` | State or structural hook `data-time-field-root` applied by the primitive. |
| `data-time-period` | State or structural hook `data-time-period` applied by the primitive. |
| `data-time-segment` | State or structural hook `data-time-segment` applied by the primitive. |
| `data-time-separator` | State or structural hook `data-time-separator` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="spinbutton"`
- **ARIA Attributes:** `aria-disabled`, `aria-hidden`, `aria-label`, `aria-readonly`, `aria-valuemax`, `aria-valuemin`, `aria-valuenow`

| Key | Action |
| :--- | :--- |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::TimeField`.
