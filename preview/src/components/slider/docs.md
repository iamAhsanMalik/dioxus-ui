The slider component allows users to select a value from a range by sliding a handle along a track.

> Built on the headless `dioxus_primitives::Slider` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add slider`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Slider;
```

## Component Structure

```rust
Slider::Root {
    value: 0.0,
    horizontal: true,
    on_value_change: |value: f64| {
        // Handle the change in slider value.
    },
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Slider::Root` | `Slider::RootProps` | `Slider::Root` sub-component. |
| `Slider::Range` | `Slider::RangeProps` | `Slider::Range` sub-component. |

## Props & API Reference

### `Slider::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<Option<f64>>` | `None` | The controlled value of the slider |
| `default_value` | `f64` | `0.0` | The default value when uncontrolled |
| `min` | `ReadSignal<f64>` | `0.0` | The minimum value |
| `max` | `ReadSignal<f64>` | `100.0` | The maximum value |
| `step` | `ReadSignal<f64>` | `1.0` | The step value |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the slider is disabled |
| `horizontal` | `bool` | `true` | Orientation of the slider |
| `inverted` | `bool` | `default` | Inverts the order of the values |
| `on_value_change` | `Callback<f64>` | `default` | Callback when value changes |
| `label` | `ReadSignal<Option<String>>` | `None` | The label for the slider (for accessibility) |

### `Slider::Range`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<Option<Range<f64>>>` | `None` | The controlled value of the range slider |
| `default_value` | `Range<f64>` | `ordered_range(0.0, 100.0)` | The default value when uncontrolled |
| `min` | `ReadSignal<f64>` | `0.0` | The minimum value |
| `max` | `ReadSignal<f64>` | `100.0` | The maximum value |
| `step` | `ReadSignal<f64>` | `1.0` | The step value |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the range slider is disabled |
| `horizontal` | `bool` | `true` | Orientation of the range slider |
| `inverted` | `bool` | `default` | Inverts the order of the values |
| `on_value_change` | `Callback<Range<f64>>` | `default` | Callback when value changes |
| `label` | `ReadSignal<Option<String>>` | `None` | The label for the range slider (for accessibility) |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-dragging` | Present while a pointer or keyboard drag operation is active. |
| `data-index` | State or structural hook `data-index` applied by the primitive. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="slider"`
- **ARIA Attributes:** `aria-orientation`, `aria-valuemax`, `aria-valuemin`, `aria-valuenow`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Slider`.
