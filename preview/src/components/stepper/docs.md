Stepper tracks multi-step workflows with `completed`, `active`, and `inactive` states and `aria-current="step"`.

> Built on the headless `dioxus_primitives::Stepper` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add stepper`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::stepper::{Stepper, StepperItem, StepperTrigger, StepperIndicator, StepperTitle, StepperDescription, StepperSeparator, StepperOrientation, StepState};
```

## Component Structure

```rust
Stepper {
    default_step: 0,
    StepperItem {
        index: 0,
        StepperTrigger {
            StepperIndicator {}
            StepperTitle { "Account" }
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Stepper` | `StepperPrimitive::RootProps` | `Stepper` sub-component. |
| `StepperItem` | `StepperPrimitive::ItemProps` | `StepperItem` sub-component. |
| `StepperTrigger` | `StepperPrimitive::TriggerProps` | `StepperTrigger` sub-component. |
| `StepperIndicator` | `StepperPrimitive::IndicatorProps` | `StepperIndicator` sub-component. |
| `StepperTitle` | `StepperPrimitive::TitleProps` | `StepperTitle` sub-component. |
| `StepperDescription` | `StepperPrimitive::DescriptionProps` | `StepperDescription` sub-component. |
| `StepperSeparator` | `StepperPrimitive::SeparatorProps` | `StepperSeparator` sub-component. |

## Props & API Reference

### `Stepper`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `active_step` | `ReadSignal<Option<usize>>` | `default` | Controlled zero-based active step index. |
| `default_step` | `usize` | `0` | Initial active step index when uncontrolled. |
| `on_step_change` | `Callback<usize>` | `default` | Callback invoked when the active step changes. |
| `linear` | `ReadSignal<bool>` | `default` | When `true`, users can only navigate to completed steps or the next step. |
| `orientation` | `ReadSignal<StepperOrientation>` | `default` | Layout direction. Defaults to `StepperOrientation::Horizontal`. |
| `aria_label` | `String` | `"Progress steps"` | Accessible label for the step list. |

### `StepperItem`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | Zero-based index of this step. |
| `disabled` | `bool` | `default` | Disable clicking this step. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `StepperOrientation` | `Horizontal`, `Vertical` |
| `StepState` | `Completed`, `Active`, `Upcoming` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-completed` | State or structural hook `data-completed` applied by the primitive. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |
| `data-stepper-description` | State or structural hook `data-stepper-description` applied by the primitive. |
| `data-stepper-indicator` | State or structural hook `data-stepper-indicator` applied by the primitive. |
| `data-stepper-item` | State or structural hook `data-stepper-item` applied by the primitive. |
| `data-stepper-root` | State or structural hook `data-stepper-root` applied by the primitive. |
| `data-stepper-separator` | State or structural hook `data-stepper-separator` applied by the primitive. |
| `data-stepper-title` | State or structural hook `data-stepper-title` applied by the primitive. |
| `data-stepper-trigger` | State or structural hook `data-stepper-trigger` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="presentation"`
- **ARIA Attributes:** `aria-current`, `aria-hidden`, `aria-label`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Stepper`.
