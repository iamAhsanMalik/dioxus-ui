Questionnaire guides users through single-select and multi-select clarifying steps with progress tracking and answer submission.

> Built on the headless `dioxus_primitives::Questionnaire` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add questionnaire`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::questionnaire::{Questionnaire, QuestionnaireHeader, QuestionnaireTitle, QuestionnaireDescription, QuestionnaireProgress, QuestionnaireStep, QuestionnaireQuestion, QuestionnaireOption};
```

## Component Structure

```rust
Questionnaire {
    total_steps: 2usize,
    QuestionnaireHeader {
        QuestionnaireTitle { "Setup" }
        QuestionnaireProgress {}
    }
    QuestionnaireStep {
        index: 0,
        question_id: "target".to_string(),
        QuestionnaireQuestion { "Choose platform" }
        QuestionnaireOption { value: "web".to_string(), "Web" }
    }
    QuestionnaireNavigation {
        QuestionnairePrev {}
        QuestionnaireNext {}
        QuestionnaireSubmit {}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Questionnaire` | `QuestionnairePrimitive::RootProps` | `Questionnaire` sub-component. |
| `QuestionnaireHeader` | `QuestionnairePrimitive::HeaderProps` | `QuestionnaireHeader` sub-component. |
| `QuestionnaireTitle` | `QuestionnairePrimitive::TitleProps` | `QuestionnaireTitle` sub-component. |
| `QuestionnaireDescription` | `QuestionnairePrimitive::DescriptionProps` | `QuestionnaireDescription` sub-component. |
| `QuestionnaireProgress` | `QuestionnairePrimitive::ProgressProps` | `QuestionnaireProgress` sub-component. |
| `QuestionnaireStep` | `QuestionnairePrimitive::StepProps` | `QuestionnaireStep` sub-component. |
| `QuestionnaireQuestion` | `QuestionnairePrimitive::QuestionProps` | `QuestionnaireQuestion` sub-component. |
| `QuestionnaireOption` | `QuestionnairePrimitive::OptionProps` | `QuestionnaireOption` sub-component. |
| `QuestionnaireNavigation` | `QuestionnairePrimitive::NavigationProps` | `QuestionnaireNavigation` sub-component. |
| `QuestionnairePrev` | `QuestionnairePrimitive::PrevProps` | `QuestionnairePrev` sub-component. |
| `QuestionnaireNext` | `QuestionnairePrimitive::NextProps` | `QuestionnaireNext` sub-component. |
| `QuestionnaireSubmit` | `QuestionnairePrimitive::SubmitProps` | `QuestionnaireSubmit` sub-component. |

## Props & API Reference

### `Questionnaire`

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

### `QuestionnaireStep`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | Zero-based step index. |
| `question_id` | `String` | `required` | Unique key stored in `QuestionnaireAnswers` for this step's question. |
| `multi_select` | `bool` | `default` | Allow selecting multiple `Option()` items in this step. Defaults to `false`. |

### `QuestionnaireOption`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `String` | `required` | Option value recorded in `QuestionnaireAnswers`. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether this option is disabled. |

### `QuestionnaireSubmit`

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
