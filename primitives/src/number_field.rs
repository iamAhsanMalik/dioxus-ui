//! Accessible numeric input primitive with increment/decrement buttons and keyboard stepping.

use crate::{data_flag, use_controlled, use_id_or, use_unique_id};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

#[derive(Clone, Copy)]
struct NumberFieldCtx {
    id: Memo<String>,
    value: Memo<Option<f64>>,
    set_value: Callback<Option<f64>>,
    min: ReadSignal<Option<f64>>,
    max: ReadSignal<Option<f64>>,
    step: ReadSignal<f64>,
    large_step: ReadSignal<f64>,
    disabled: ReadSignal<bool>,
    read_only: ReadSignal<bool>,
    invalid: ReadSignal<bool>,
}

fn safe_positive_step(raw: f64, fallback: f64) -> f64 {
    if raw.is_finite() && raw > 0.0 {
        raw
    } else {
        fallback
    }
}

impl NumberFieldCtx {
    fn clamp(&self, v: f64) -> f64 {
        let mut out = v;
        if let Some(min) = (self.min)() {
            out = out.max(min);
        }
        if let Some(max) = (self.max)() {
            out = out.min(max);
        }
        out
    }

    fn step_by(&self, delta: f64) {
        if (self.disabled)() || (self.read_only)() || !delta.is_finite() || delta == 0.0 {
            return;
        }
        let base = (self.value)().unwrap_or_else(|| (self.min)().unwrap_or(0.0));
        let next = self.clamp(base + delta);
        self.set_value.call(Some(next));
    }

    fn can_increment(&self) -> bool {
        if (self.disabled)() || (self.read_only)() {
            return false;
        }
        match ((self.value)(), (self.max)()) {
            (Some(v), Some(max)) => v < max,
            _ => true,
        }
    }

    fn can_decrement(&self) -> bool {
        if (self.disabled)() || (self.read_only)() {
            return false;
        }
        match ((self.value)(), (self.min)()) {
            (Some(v), Some(min)) => v > min,
            _ => true,
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional ID for the numeric input element.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Controlled numeric value.
    #[props(default)]
    pub value: ReadSignal<Option<Option<f64>>>,

    /// Default uncontrolled numeric value.
    #[props(default)]
    pub default_value: Option<f64>,

    /// Called whenever the numeric value changes.
    #[props(default)]
    pub on_value_change: Callback<Option<f64>>,

    /// Minimum allowed value.
    #[props(default)]
    pub min: ReadSignal<Option<f64>>,

    /// Maximum allowed value.
    #[props(default)]
    pub max: ReadSignal<Option<f64>>,

    /// Step delta for ArrowUp/Down and Increment/Decrement buttons (defaults to `1.0`).
    #[props(default = ReadSignal::new(Signal::new(1.0)))]
    pub step: ReadSignal<f64>,

    /// Larger step delta for PageUp/PageDown (defaults to `10.0`).
    #[props(default = ReadSignal::new(Signal::new(10.0)))]
    pub large_step: ReadSignal<f64>,

    /// Whether the number field is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether the number field is read-only.
    #[props(default)]
    pub read_only: ReadSignal<bool>,

    /// Whether the number field is invalid (`aria-invalid="true"`).
    #[props(default)]
    pub invalid: ReadSignal<bool>,

    /// Additional attributes applied to the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// NumberField parts (`Group`, `Decrement`, `Input`, `Increment`).
    pub children: Element,
}

/// Root container managing numeric value state, clamping, and keyboard stepping.
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::NumberField;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         NumberField::Root {
///             default_value: Some(10.0),
///             min: Some(0.0),
///             max: Some(100.0),
///             NumberField::Group {
///                 NumberField::Decrement { "-" }
///                 NumberField::Input {}
///                 NumberField::Increment { "+" }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let gen_id = use_unique_id();
    let id = use_id_or(gen_id, props.id);
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);

    use_context_provider(|| NumberFieldCtx {
        id,
        value,
        set_value,
        min: props.min,
        max: props.max,
        step: props.step,
        large_step: props.large_step,
        disabled: props.disabled,
        read_only: props.read_only,
        invalid: props.invalid,
    });

    let disabled = (props.disabled)();
    let read_only = (props.read_only)();
    let invalid = (props.invalid)();

    rsx! {
        div {
            "data-number-field": "true",
            "data-disabled": data_flag(disabled),
            "data-readonly": data_flag(read_only),
            "data-invalid": data_flag(invalid),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional attributes applied to the group element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Grouped controls (`Decrement`, `Input`, `Increment`).
    pub children: Element,
}

/// Semantic group wrapping the input and stepper buttons (`role="group"`).
#[component]
pub fn Group(props: GroupProps) -> Element {
    let ctx: NumberFieldCtx = use_context();

    rsx! {
        div {
            role: "group",
            "data-disabled": data_flag((ctx.disabled)()),
            "data-readonly": data_flag((ctx.read_only)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Optional placeholder when empty.
    #[props(default)]
    pub placeholder: Option<String>,

    /// Additional attributes applied to the `<input>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Accessible spinbutton input supporting direct typing and Arrow/PageUp/PageDown/Home/End keys.
#[component]
pub fn Input(props: InputProps) -> Element {
    let ctx: NumberFieldCtx = use_context();
    let disabled = (ctx.disabled)();
    let read_only = (ctx.read_only)();
    let invalid = (ctx.invalid)();
    let current = (ctx.value)();
    let mut draft = use_signal(|| None::<String>);
    let display_val = draft().unwrap_or_else(|| current.map(format_number).unwrap_or_default());

    let mut commit_draft = move || {
        if let Some(raw) = draft() {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                ctx.set_value.call(None);
            } else if let Ok(parsed) = trimmed
                .replace('\u{2212}', "-")
                .replace(',', "")
                .parse::<f64>()
            {
                if parsed.is_finite() {
                    ctx.set_value.call(Some(ctx.clamp(parsed)));
                }
            }
            draft.set(None);
        }
    };

    rsx! {
        input {
            id: (ctx.id)(),
            r#type: "text",
            inputmode: "decimal",
            role: "spinbutton",
            value: display_val,
            placeholder: props.placeholder,
            disabled,
            readonly: read_only,
            aria_valuenow: current.map(format_number),
            aria_valuemin: (ctx.min)().map(format_number),
            aria_valuemax: (ctx.max)().map(format_number),
            aria_disabled: disabled.then_some("true"),
            aria_readonly: read_only.then_some("true"),
            aria_invalid: invalid.then_some("true"),
            "data-disabled": data_flag(disabled),
            "data-readonly": data_flag(read_only),
            "data-invalid": data_flag(invalid),
            oninput: move |evt| {
                let raw = evt.value();
                let trimmed = raw.trim();
                draft.set(Some(raw.clone()));
                if trimmed.is_empty() {
                    ctx.set_value.call(None);
                } else if matches!(trimmed, "-" | "." | "-." | "+") || trimmed.ends_with('.') {
                    // Preserve intermediate numeric typing before clamping on blur/Enter.
                } else if let Ok(parsed) = trimmed.replace('\u{2212}', "-").replace(',', "").parse::<f64>() {
                    if parsed.is_finite() {
                        ctx.set_value.call(Some(parsed));
                    }
                }
            },
            onblur: move |_| {
                commit_draft();
            },
            onkeydown: move |evt: KeyboardEvent| {
                if (ctx.disabled)() || (ctx.read_only)() {
                    return;
                }
                let step = safe_positive_step((ctx.step)(), 1.0);
                let large_step = safe_positive_step((ctx.large_step)(), step * 10.0);
                let shift = evt.modifiers().shift();
                match evt.key() {
                    Key::Named(NamedKey::Enter) => {
                        commit_draft();
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        draft.set(None);
                        ctx.step_by(if shift { step * 10.0 } else { step });
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        draft.set(None);
                        ctx.step_by(if shift { -step * 10.0 } else { -step });
                    }
                    Key::Named(NamedKey::PageUp) => {
                        evt.prevent_default();
                        draft.set(None);
                        ctx.step_by(large_step);
                    }
                    Key::Named(NamedKey::PageDown) => {
                        evt.prevent_default();
                        draft.set(None);
                        ctx.step_by(-large_step);
                    }
                    Key::Named(NamedKey::Home) => {
                        if let Some(min) = (ctx.min)() {
                            evt.prevent_default();
                            draft.set(None);
                            ctx.set_value.call(Some(min));
                        }
                    }
                    Key::Named(NamedKey::End) => {
                        if let Some(max) = (ctx.max)() {
                            evt.prevent_default();
                            draft.set(None);
                            ctx.set_value.call(Some(max));
                        }
                    }
                    _ => {}
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Increment`].
#[derive(Props, Clone, PartialEq)]
pub struct IncrementProps {
    /// Additional attributes applied to the button element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Button label or icon.
    pub children: Element,
}

/// Button that increments the numeric value by `step`.
#[component]
pub fn Increment(props: IncrementProps) -> Element {
    let ctx: NumberFieldCtx = use_context();
    let enabled = ctx.can_increment();

    rsx! {
        button {
            r#type: "button",
            tabindex: "-1",
            aria_label: "Increase",
            disabled: !enabled,
            "data-disabled": data_flag(!enabled),
            onclick: move |_| ctx.step_by(safe_positive_step((ctx.step)(), 1.0)),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Decrement`].
#[derive(Props, Clone, PartialEq)]
pub struct DecrementProps {
    /// Additional attributes applied to the button element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Button label or icon.
    pub children: Element,
}

/// Button that decrements the numeric value by `step`.
#[component]
pub fn Decrement(props: DecrementProps) -> Element {
    let ctx: NumberFieldCtx = use_context();
    let enabled = ctx.can_decrement();

    rsx! {
        button {
            r#type: "button",
            tabindex: "-1",
            aria_label: "Decrease",
            disabled: !enabled,
            "data-disabled": data_flag(!enabled),
            onclick: move |_| ctx.step_by(-safe_positive_step((ctx.step)(), 1.0)),
            ..props.attributes,
            {props.children}
        }
    }
}

fn format_number(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    // Strip IEEE-754 representation drift (e.g. 0.1 + 0.2 = 0.30000000000000004).
    let rounded = format!("{v:.10}");
    let trimmed = rounded.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}
