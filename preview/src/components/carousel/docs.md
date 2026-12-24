Carousels cycle through slides with keyboard navigation, previous/next controls, and indicator tabs.

> Built on the headless `dioxus_primitives::Carousel` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add carousel`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Carousel;
use dioxus_components::carousel::CarouselOrientation;
```

## Component Structure

```rust
Carousel::Root {
    count: 3usize,
    Carousel::Viewport {
        Carousel::Track {
            Carousel::Slide { index: 0, "Slide 1" }
            Carousel::Slide { index: 1, "Slide 2" }
            Carousel::Slide { index: 2, "Slide 3" }
        }
    }
    Carousel::Previous {}
    Carousel::Next {}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Carousel::Root` | `dioxus_primitives::Carousel::RootProps` | `Carousel::Root` sub-component. |
| `Carousel::Viewport` | `dioxus_primitives::Carousel::ViewportProps` | `Carousel::Viewport` sub-component. |
| `Carousel::Track` | `dioxus_primitives::Carousel::TrackProps` | `Carousel::Track` sub-component. |
| `Carousel::Slide` | `dioxus_primitives::Carousel::SlideProps` | `Carousel::Slide` sub-component. |
| `Carousel::Previous` | `dioxus_primitives::Carousel::PreviousProps` | `Carousel::Previous` sub-component. |
| `Carousel::Next` | `dioxus_primitives::Carousel::NextProps` | `Carousel::Next` sub-component. |
| `Carousel::Indicators` | `dioxus_primitives::Carousel::IndicatorsProps` | `Carousel::Indicators` sub-component. |
| `Carousel::Indicator` | `dioxus_primitives::Carousel::IndicatorProps` | `Carousel::Indicator` sub-component. |

## Props & API Reference

### `Carousel::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `count` | `ReadSignal<usize>` | `required` | Total number of slides in the carousel. |
| `index` | `ReadSignal<Option<usize>>` | `default` | Controlled active slide index. |
| `default_index` | `usize` | `0` | Initial active slide index when uncontrolled. |
| `on_index_change` | `Callback<usize>` | `default` | Callback fired when the active slide index changes. |
| `loop_slides` | `ReadSignal<bool>` | `default` | Wrap around from the last slide to the first and vice versa. |
| `orientation` | `ReadSignal<CarouselOrientation>` | `default` | Axis of slide transitions. |
| `aria_label` | `String` | `"Carousel"` | Accessible label for the carousel region. |

### `Carousel::Slide`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | Zero-based slide index. |

### `Carousel::Indicator`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | Zero-based slide index targeted by this indicator. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `CarouselOrientation` | `Horizontal`, `Vertical` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-carousel-indicator` | State or structural hook `data-carousel-indicator` applied by the primitive. |
| `data-carousel-indicators` | State or structural hook `data-carousel-indicators` applied by the primitive. |
| `data-carousel-next` | State or structural hook `data-carousel-next` applied by the primitive. |
| `data-carousel-prev` | State or structural hook `data-carousel-prev` applied by the primitive. |
| `data-carousel-root` | State or structural hook `data-carousel-root` applied by the primitive. |
| `data-carousel-slide` | State or structural hook `data-carousel-slide` applied by the primitive. |
| `data-carousel-track` | State or structural hook `data-carousel-track` applied by the primitive. |
| `data-carousel-viewport` | State or structural hook `data-carousel-viewport` applied by the primitive. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="region"`, `role="tab"`, `role="tablist"`
- **ARIA Attributes:** `aria-hidden`, `aria-label`, `aria-roledescription`, `aria-selected`

| Key | Action |
| :--- | :--- |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Carousel`.
