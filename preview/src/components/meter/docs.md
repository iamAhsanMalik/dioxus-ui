Meter visualizes a scalar measurement within a known range using `role="meter"`.

> Built on the headless `dioxus_primitives::Meter` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add meter`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::meter::{Meter, MeterLabel, MeterValue, MeterTrack, MeterIndicator};
```

## Component Structure

```rust
Meter {
    value: 72.0,
    min: 0.0,
    max: 100.0,
    MeterLabel { "Storage" }
    MeterValue {}
    MeterTrack { MeterIndicator {} }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Meter` | `MeterPrimitive::RootProps` | `Meter` sub-component. |
| `MeterLabel` | `MeterPrimitive::LabelProps` | `MeterLabel` sub-component. |
| `MeterValue` | `MeterPrimitive::ValueProps` | `MeterValue` sub-component. |
| `MeterTrack` | `MeterPrimitive::TrackProps` | `MeterTrack` sub-component. |
| `MeterIndicator` | `MeterPrimitive::IndicatorProps` | `MeterIndicator` sub-component. |

## Props & API Reference

### `Meter`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<f64>` | `required` | Current numeric value. |
| `min` | `ReadSignal<f64>` | `0.0` | Minimum range value (defaults to `0.0`). |
| `max` | `ReadSignal<f64>` | `100.0` | Maximum range value (defaults to `100.0`). |
| `aria_valuetext` | `ReadSignal<Option<String>>` | `default` | Optional accessible value text override for `aria-valuetext`. |
| `label_id` | `ReadSignal<Option<String>>` | `default` | Optional ID for the meter label element. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-max` | State or structural hook `data-max` applied by the primitive. |
| `data-meter-indicator` | State or structural hook `data-meter-indicator` applied by the primitive. |
| `data-meter-track` | State or structural hook `data-meter-track` applied by the primitive. |
| `data-min` | State or structural hook `data-min` applied by the primitive. |
| `data-value` | State or structural hook `data-value` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="meter"`
- **ARIA Attributes:** `aria-hidden`, `aria-labelledby`, `aria-valuemax`, `aria-valuemin`, `aria-valuenow`, `aria-valuetext`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Meter`.
