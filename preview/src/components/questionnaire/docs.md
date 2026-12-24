Questionnaire guides users through single-select and multi-select clarifying steps with progress tracking and answer submission.

> Built on the headless `dioxus_primitives::Questionnaire` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add questionnaire`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Questionnaire;
```

## Component Structure

```rust
Questionnaire::Root {
    total_steps: 2usize,
    Questionnaire::Header {
        Questionnaire::Title { "Setup" }
        Questionnaire::Progress {}
    }
    Questionnaire::Step {
        index: 0,
        question_id: "target".to_string(),
        Questionnaire::Question { "Choose platform" }
        Questionnaire::Option { value: "web".to_string(), "Web" }
    }
    Questionnaire::Navigation {
        Questionnaire::Prev {}
        Questionnaire::Next {}
        Questionnaire::Submit {}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Questionnaire::Root` | `dioxus_primitives::Questionnaire::RootProps` | `Questionnaire::Root` sub-component. |
| `Questionnaire::Header` | `dioxus_primitives::Questionnaire::HeaderProps` | `Questionnaire::Header` sub-component. |
| `Questionnaire::Title` | `dioxus_primitives::Questionnaire::TitleProps` | `Questionnaire::Title` sub-component. |
| `Questionnaire::Description` | `dioxus_primitives::Questionnaire::DescriptionProps` | `Questionnaire::Description` sub-component. |
| `Questionnaire::Progress` | `dioxus_primitives::Questionnaire::ProgressProps` | `Questionnaire::Progress` sub-component. |
| `Questionnaire::Step` | `dioxus_primitives::Questionnaire::StepProps` | `Questionnaire::Step` sub-component. |
| `Questionnaire::Question` | `dioxus_primitives::Questionnaire::QuestionProps` | `Questionnaire::Question` sub-component. |
| `Questionnaire::Option` | `dioxus_primitives::Questionnaire::OptionProps` | `Questionnaire::Option` sub-component. |
| `Questionnaire::Navigation` | `dioxus_primitives::Questionnaire::NavigationProps` | `Questionnaire::Navigation` sub-component. |
| `Questionnaire::Prev` | `dioxus_primitives::Questionnaire::PrevProps` | `Questionnaire::Prev` sub-component. |
| `Questionnaire::Next` | `dioxus_primitives::Questionnaire::NextProps` | `Questionnaire::Next` sub-component. |
| `Questionnaire::Submit` | `dioxus_primitives::Questionnaire::SubmitProps` | `Questionnaire::Submit` sub-component. |

## Props & API Reference

### `Questionnaire::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `total_steps` | `ReadSignal<usize>` | `required` | Total number of steps in the questionnaire. |
| `active_step` | `ReadSignal<Option<usize>>` | `default` | Controlled zero-based active step index. |
| `default_step` | `usize` | `0` | Initial zero-based step index when uncontrolled. |
| `on_step_change` | `Callback<usize>` | `default` | Callback invoked when the active step changes. |
| `answers` | `ReadSignal<Option<QuestionnaireAnswers>>` | `default` | Controlled answers map. |
| `default_answers` | `QuestionnaireAnswers` | `default` | Initial answers map when uncontrolled. |
| `on_answers_change` | `Callback<QuestionnaireAnswers>` | `default` | Callback invoked whenever an option selection changes. |
| `on_submit` | `Callback<QuestionnaireAnswers>` | `default` | Callback invoked when `Submit` is clicked. |
| `aria_label` | `String` | `"Questionnaire"` | Accessible label for the questionnaire region. |

### `Questionnaire::Step`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | Zero-based step index. |
| `question_id` | `String` | `required` | Unique key stored in `QuestionnaireAnswers` for this step's question. |
| `multi_select` | `bool` | `default` | Allow selecting multiple `Option()` items in this step. Defaults to `false`. |

### `Questionnaire::Option`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `String` | `required` | Option value recorded in `QuestionnaireAnswers`. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether this option is disabled. |

### `Questionnaire::Submit`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `default` | Whether submission is disabled. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-current` | State or structural hook `data-current` applied by the primitive. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-index` | State or structural hook `data-index` applied by the primitive. |
| `data-question-id` | State or structural hook `data-question-id` applied by the primitive. |
| `data-questionnaire-description` | State or structural hook `data-questionnaire-description` applied by the primitive. |
| `data-questionnaire-header` | State or structural hook `data-questionnaire-header` applied by the primitive. |
| `data-questionnaire-navigation` | State or structural hook `data-questionnaire-navigation` applied by the primitive. |
| `data-questionnaire-next` | State or structural hook `data-questionnaire-next` applied by the primitive. |
| `data-questionnaire-option` | State or structural hook `data-questionnaire-option` applied by the primitive. |
| `data-questionnaire-prev` | State or structural hook `data-questionnaire-prev` applied by the primitive. |
| `data-questionnaire-progress` | State or structural hook `data-questionnaire-progress` applied by the primitive. |
| `data-questionnaire-question` | State or structural hook `data-questionnaire-question` applied by the primitive. |
| `data-questionnaire-root` | State or structural hook `data-questionnaire-root` applied by the primitive. |
| `data-questionnaire-step` | State or structural hook `data-questionnaire-step` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="region"`, `role="status"`
- **ARIA Attributes:** `aria-checked`, `aria-label`, `aria-live`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Questionnaire`.
