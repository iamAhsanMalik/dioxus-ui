//! Headless multi-step interactive questionnaire primitive (`Questionnaire::Root`, `Header`,
//! `Title`, `Description`, `Progress`, `Step`, `Question`, `Option`, `Navigation`, `Prev`,
//! `Next`, `Submit`) for AI follow-up clarifying flows and guided surveys.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Map of question key -> selected option values.
pub type QuestionnaireAnswers = BTreeMap<String, Vec<String>>;

/// Updates a question's answer list for either single-select or multi-select mode.
pub fn toggle_answer(
    answers: &QuestionnaireAnswers,
    question: &str,
    value: &str,
    multi_select: bool,
) -> QuestionnaireAnswers {
    let mut next = answers.clone();
    if multi_select {
        let entry = next.entry(question.to_string()).or_default();
        if let Some(pos) = entry.iter().position(|v| v == value) {
            entry.remove(pos);
        } else {
            entry.push(value.to_string());
        }
    } else {
        next.insert(question.to_string(), vec![value.to_string()]);
    }
    next
}

#[derive(Clone, Copy)]
struct QuestionnaireContext {
    step: Memo<usize>,
    set_step: Callback<usize>,
    total_steps: ReadSignal<usize>,
    answers: Memo<QuestionnaireAnswers>,
    set_answers: Callback<QuestionnaireAnswers>,
    on_submit: Callback<QuestionnaireAnswers>,
    active_question: Signal<Option<(String, bool)>>,
}

fn is_current_step_invalid(ctx: &QuestionnaireContext) -> bool {
    if let Some((qid, true)) = ctx.active_question.read().as_ref() {
        (ctx.answers)().get(qid).is_none_or(|vals| vals.is_empty())
    } else {
        false
    }
}

#[derive(Clone)]
struct StepContext {
    question_id: String,
    multi_select: bool,
    option_refs: Signal<Vec<(String, bool, Rc<MountedData>)>>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Total number of steps in the questionnaire.
    pub total_steps: ReadSignal<usize>,

    /// Controlled zero-based active step index.
    #[props(default)]
    pub active_step: ReadSignal<Option<usize>>,

    /// Initial zero-based step index when uncontrolled.
    #[props(default = 0)]
    pub default_step: usize,

    /// Callback invoked when the active step changes.
    #[props(default)]
    pub on_step_change: Callback<usize>,

    /// Controlled answers map.
    #[props(default)]
    pub answers: ReadSignal<Option<QuestionnaireAnswers>>,

    /// Initial answers map when uncontrolled.
    #[props(default)]
    pub default_answers: QuestionnaireAnswers,

    /// Callback invoked whenever an option selection changes.
    #[props(default)]
    pub on_answers_change: Callback<QuestionnaireAnswers>,

    /// Callback invoked when [`Submit`] is clicked.
    #[props(default)]
    pub on_submit: Callback<QuestionnaireAnswers>,

    /// Accessible label for the questionnaire region.
    #[props(default = "Questionnaire".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root `<form>` / container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Questionnaire subcomponents.
    pub children: Element,
}

/// Root container managing step progression and selected answers.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Questionnaire;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Questionnaire::Root {
///             total_steps: 2usize,
///             Questionnaire::Header {
///                 Questionnaire::Title { "Project Setup" }
///                 Questionnaire::Progress {}
///             }
///             Questionnaire::Step {
///                 index: 0,
///                 question_id: "target".to_string(),
///                 Questionnaire::Question { "Select target platform" }
///                 Questionnaire::Option { value: "web".to_string(), "Web (WASM)" }
///                 Questionnaire::Option { value: "desktop".to_string(), "Desktop" }
///             }
///             Questionnaire::Navigation {
///                 Questionnaire::Prev { "Back" }
///                 Questionnaire::Next { "Continue" }
///                 Questionnaire::Submit { "Finish" }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let (step, set_step) =
        use_controlled(props.active_step, props.default_step, props.on_step_change);
    let (answers, set_answers) = use_controlled(
        props.answers,
        props.default_answers.clone(),
        props.on_answers_change,
    );
    let active_question = use_signal(|| None::<(String, bool)>);

    use_context_provider(|| QuestionnaireContext {
        step,
        set_step,
        total_steps: props.total_steps,
        answers,
        set_answers,
        on_submit: props.on_submit,
        active_question,
    });

    let total_steps = (props.total_steps)().max(1);

    rsx! {
        div {
            role: "region",
            aria_label: "{props.aria_label}",
            "data-questionnaire-root": "",
            "data-step": "{step()}",
            "data-total-steps": "{total_steps}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes applied to the header.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Title, description, and progress children.
    pub children: Element,
}

/// Header container for [`Title`], [`Description`], and [`Progress`].
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        div {
            "data-questionnaire-header": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes applied to the title heading.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Title text.
    pub children: Element,
}

/// Questionnaire heading.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! {
        h3 {
            "data-questionnaire-title": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes applied to the description paragraph.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Supporting description text.
    pub children: Element,
}

/// Supporting description text for the questionnaire.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    rsx! {
        p {
            "data-questionnaire-description": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Progress`].
#[derive(Props, Clone, PartialEq)]
pub struct ProgressProps {
    /// Additional HTML attributes applied to the progress indicator.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Step progress indicator (`Step X of Y`).
#[component]
pub fn Progress(props: ProgressProps) -> Element {
    let ctx: QuestionnaireContext = use_context();
    let current = (ctx.step)() + 1;
    let total = (ctx.total_steps)().max(1);
    let label = format!("Step {current} of {total}");

    rsx! {
        div {
            role: "status",
            aria_live: "polite",
            "data-questionnaire-progress": "",
            "data-current": "{current}",
            "data-total": "{total}",
            ..props.attributes,
            "{label}"
        }
    }
}

/// Props for [`Step`].
#[derive(Props, Clone, PartialEq)]
pub struct StepProps {
    /// Zero-based step index.
    pub index: usize,

    /// Unique key stored in [`QuestionnaireAnswers`] for this step's question.
    pub question_id: String,

    /// Allow selecting multiple [`Option()`] items in this step. Defaults to `false`.
    #[props(default)]
    pub multi_select: bool,

    /// Require at least one selected option before advancing via [`Next`] or [`Submit`].
    #[props(default)]
    pub required: bool,

    /// Additional HTML attributes applied to the step panel.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`Question`] and [`Option()`] children.
    pub children: Element,
}

/// Conditional step panel rendered only when `index` matches the active step.
#[component]
pub fn Step(props: StepProps) -> Element {
    let mut ctx: QuestionnaireContext = use_context();
    let is_active = (ctx.step)() == props.index;
    if !is_active {
        return rsx! {};
    }

    let option_refs = use_signal(Vec::new);
    let qid_for_meta = props.question_id.clone();
    let required = props.required;
    let step_index = props.index;
    use_effect(move || {
        if (ctx.step)() == step_index {
            ctx.active_question
                .set(Some((qid_for_meta.clone(), required)));
        }
    });

    use_context_provider(|| StepContext {
        question_id: props.question_id.clone(),
        multi_select: props.multi_select,
        option_refs,
    });

    rsx! {
        div {
            role: if props.multi_select { "group" } else { "radiogroup" },
            aria_required: props.required.then_some("true"),
            "data-questionnaire-step": "",
            "data-index": "{props.index}",
            "data-question-id": "{props.question_id}",
            "data-required": data_flag(props.required),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Question`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionProps {
    /// Additional HTML attributes applied to the question prompt.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Question prompt text.
    pub children: Element,
}

/// Prompt heading for a [`Step`].
#[component]
pub fn Question(props: QuestionProps) -> Element {
    rsx! {
        div {
            "data-questionnaire-question": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Option()`].
#[derive(Props, Clone, PartialEq)]
pub struct OptionProps {
    /// Option value recorded in [`QuestionnaireAnswers`].
    pub value: String,

    /// Whether this option is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Additional HTML attributes applied to the option button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Option label or card content.
    pub children: Element,
}

/// Selectable choice button inside a [`Step`].
#[component]
pub fn Option(props: OptionProps) -> Element {
    let ctx: QuestionnaireContext = use_context();
    let mut step_ctx: StepContext = use_context();
    let disabled = (props.disabled)();

    let selected = (ctx.answers)()
        .get(&step_ctx.question_id)
        .is_some_and(|vals| vals.iter().any(|v| v == &props.value));

    let role = if step_ctx.multi_select {
        "checkbox"
    } else {
        "radio"
    };
    let qid = step_ctx.question_id.clone();
    let qid_key = step_ctx.question_id.clone();
    let val = props.value.clone();
    let val_mount = props.value.clone();
    let val_drop = props.value.clone();
    let val_key = props.value.clone();
    let multi = step_ctx.multi_select;
    let mut refs_drop = step_ctx.option_refs;
    use_drop(move || {
        if let Ok(mut refs) = refs_drop.try_write() {
            refs.retain(|(v, _, _)| v != &val_drop);
        }
    });

    rsx! {
        button {
            r#type: "button",
            role: "{role}",
            aria_checked: if selected { "true" } else { "false" },
            disabled,
            "data-questionnaire-option": "",
            "data-value": "{props.value}",
            "data-selected": data_flag(selected),
            "data-disabled": data_flag(disabled),
            onmounted: move |evt| {
                let mut refs = step_ctx.option_refs.write();
                if let Some(entry) = refs.iter_mut().find(|(v, _, _)| v == &val_mount) {
                    entry.1 = disabled;
                    entry.2 = evt.data();
                } else {
                    refs.push((val_mount.clone(), disabled, evt.data()));
                }
            },
            onclick: move |_| {
                if !disabled {
                    let next = toggle_answer(&(ctx.answers)(), &qid, &val, multi);
                    ctx.set_answers.call(next);
                }
            },
            onkeydown: move |evt| {
                if disabled || multi {
                    return;
                }
                let key = evt.key();
                if !matches!(
                    key,
                    Key::Named(
                        NamedKey::ArrowDown
                            | NamedKey::ArrowRight
                            | NamedKey::ArrowUp
                            | NamedKey::ArrowLeft
                            | NamedKey::Home
                            | NamedKey::End
                    )
                ) {
                    return;
                }
                let enabled: Vec<(String, Rc<MountedData>)> = step_ctx
                    .option_refs
                    .read()
                    .iter()
                    .filter(|(_, is_dis, _)| !*is_dis)
                    .map(|(v, _, md)| (v.clone(), md.clone()))
                    .collect();
                let Some(pos) = enabled.iter().position(|(v, _)| v == &val_key) else {
                    return;
                };
                evt.prevent_default();
                let next_idx = match key {
                    Key::Named(NamedKey::ArrowDown | NamedKey::ArrowRight) => {
                        (pos + 1) % enabled.len()
                    }
                    Key::Named(NamedKey::ArrowUp | NamedKey::ArrowLeft) => {
                        (pos + enabled.len() - 1) % enabled.len()
                    }
                    Key::Named(NamedKey::Home) => 0,
                    Key::Named(NamedKey::End) => enabled.len() - 1,
                    _ => return,
                };
                let (next_val, next_md) = enabled[next_idx].clone();
                let next_answers = toggle_answer(&(ctx.answers)(), &qid_key, &next_val, false);
                ctx.set_answers.call(next_answers);
                spawn(async move {
                    let _ = next_md.set_focus(true).await;
                });
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Navigation`].
#[derive(Props, Clone, PartialEq)]
pub struct NavigationProps {
    /// Additional HTML attributes applied to the navigation footer.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`Prev`], [`Next`], and [`Submit`] buttons.
    pub children: Element,
}

/// Footer container for step navigation buttons.
#[component]
pub fn Navigation(props: NavigationProps) -> Element {
    rsx! {
        div {
            "data-questionnaire-navigation": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Prev`].
#[derive(Props, Clone, PartialEq)]
pub struct PrevProps {
    /// Additional HTML attributes applied to the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Button label; defaults to `"Back"`.
    #[props(default)]
    pub children: Element,
}

/// Button navigating to the previous step (disabled on step 0).
#[component]
pub fn Prev(props: PrevProps) -> Element {
    let ctx: QuestionnaireContext = use_context();
    let current = (ctx.step)();
    let disabled = current == 0;
    let has_custom = props.children != VNode::empty();

    rsx! {
        button {
            r#type: "button",
            disabled,
            "data-questionnaire-prev": "",
            "data-disabled": data_flag(disabled),
            onclick: move |_| {
                if current > 0 {
                    ctx.set_step.call(current - 1);
                }
            },
            ..props.attributes,
            if has_custom {
                {props.children}
            } else {
                "Back"
            }
        }
    }
}

/// Props for [`Next`].
#[derive(Props, Clone, PartialEq)]
pub struct NextProps {
    /// Additional HTML attributes applied to the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Button label; defaults to `"Next"`.
    #[props(default)]
    pub children: Element,
}

/// Button advancing to the next step (hidden on the final step).
#[component]
pub fn Next(props: NextProps) -> Element {
    let ctx: QuestionnaireContext = use_context();
    let current = (ctx.step)();
    let total = (ctx.total_steps)().max(1);
    if current + 1 >= total {
        return rsx! {};
    }
    let disabled = is_current_step_invalid(&ctx);
    let has_custom = props.children != VNode::empty();

    rsx! {
        button {
            r#type: "button",
            disabled,
            "data-questionnaire-next": "",
            "data-disabled": data_flag(disabled),
            onclick: move |_| {
                if !disabled {
                    ctx.set_step.call(current + 1);
                }
            },
            ..props.attributes,
            if has_custom {
                {props.children}
            } else {
                "Next"
            }
        }
    }
}

/// Props for [`Submit`].
#[derive(Props, Clone, PartialEq)]
pub struct SubmitProps {
    /// Whether submission is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Additional HTML attributes applied to the submit button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Button label; defaults to `"Submit"`.
    #[props(default)]
    pub children: Element,
}

/// Final submission button (rendered on the last step) invoking `on_submit` with all answers.
#[component]
pub fn Submit(props: SubmitProps) -> Element {
    let ctx: QuestionnaireContext = use_context();
    let current = (ctx.step)();
    let total = (ctx.total_steps)().max(1);
    if current + 1 < total {
        return rsx! {};
    }
    let disabled = (props.disabled)() || is_current_step_invalid(&ctx);
    let has_custom = props.children != VNode::empty();

    rsx! {
        button {
            r#type: "button",
            disabled,
            "data-questionnaire-submit": "",
            "data-disabled": data_flag(disabled),
            onclick: move |_| {
                if !disabled {
                    ctx.on_submit.call((ctx.answers)());
                }
            },
            ..props.attributes,
            if has_custom {
                {props.children}
            } else {
                "Submit"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{toggle_answer, QuestionnaireAnswers};

    #[test]
    fn toggle_answer_supports_single_and_multi_select() {
        let answers = QuestionnaireAnswers::new();
        let single = toggle_answer(&answers, "role", "dev", false);
        assert_eq!(single.get("role").unwrap(), &vec!["dev".to_string()]);
        let replaced = toggle_answer(&single, "role", "design", false);
        assert_eq!(replaced.get("role").unwrap(), &vec!["design".to_string()]);

        let m1 = toggle_answer(&answers, "tags", "rust", true);
        let m2 = toggle_answer(&m1, "tags", "wasm", true);
        assert_eq!(
            m2.get("tags").unwrap(),
            &vec!["rust".to_string(), "wasm".to_string()]
        );
        let m3 = toggle_answer(&m2, "tags", "rust", true);
        assert_eq!(m3.get("tags").unwrap(), &vec!["wasm".to_string()]);
    }
}
