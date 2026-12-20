use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Minus};
use dioxus_primitives::Checkbox;
pub use dioxus_primitives::Checkbox::CheckboxState;
use dioxus_primitives::Sound::{play_sound, SoundEvent};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/checkbox/style.css")]
pub struct Styles;

/// Size preset for [`Checkbox()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxSize {
    /// Compact checkbox (`1rem`).
    Sm,
    /// Standard checkbox (`1.25rem`, default).
    #[default]
    Md,
    /// Large touch-friendly checkbox (`1.5rem`).
    Lg,
}

impl CheckboxSize {
    fn as_str(self) -> &'static str {
        match self {
            CheckboxSize::Sm => "sm",
            CheckboxSize::Md => "md",
            CheckboxSize::Lg => "lg",
        }
    }
}

/// Semantic accent variant for [`Checkbox()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxVariant {
    /// Primary accent (default).
    #[default]
    Default,
    /// Success green accent.
    Success,
    /// Warning amber accent.
    Warning,
    /// Danger red accent.
    Danger,
    /// Info blue accent.
    Info,
}

impl CheckboxVariant {
    fn as_str(self) -> &'static str {
        match self {
            CheckboxVariant::Default => "default",
            CheckboxVariant::Success => "success",
            CheckboxVariant::Warning => "warning",
            CheckboxVariant::Danger => "danger",
            CheckboxVariant::Info => "info",
        }
    }
}

/// Props for the styled [`Checkbox()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct CheckboxProps {
    /// Controlled tri-state value (`Checked`, `Unchecked`, `Indeterminate`).
    #[props(default)]
    pub checked: ReadSignal<Option<CheckboxState>>,

    /// Initial tri-state value when uncontrolled.
    #[props(default = CheckboxState::Unchecked)]
    pub default_checked: CheckboxState,

    /// Convenience flag that renders the indeterminate (`Minus`) visual state.
    #[props(default)]
    pub indeterminate: bool,

    /// Mark the checkbox as invalid (error ring + `aria-invalid="true"`).
    #[props(default)]
    pub invalid: bool,

    /// Whether the checkbox is required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// Whether the checkbox is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional form field name.
    #[props(default)]
    pub name: ReadSignal<String>,

    /// Optional form field value.
    #[props(default = ReadSignal::new(Signal::new("on".to_string())))]
    pub value: ReadSignal<String>,

    /// Callback fired when the checked state changes.
    #[props(default)]
    pub on_checked_change: Callback<CheckboxState>,

    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: CheckboxSize,

    /// Semantic accent variant (`Default`, `Success`, `Warning`, `Danger`, `Info`).
    #[props(default)]
    pub variant: CheckboxVariant,

    /// Optional accessible label rendered next to the checkbox (expands clickable hit area).
    #[props(default)]
    pub label: Option<String>,

    /// Optional helper description rendered beneath `label`.
    #[props(default)]
    pub description: Option<String>,

    /// Render the labeled checkbox inside a bordered selectable card.
    #[props(default)]
    pub card: bool,

    /// Suppress tactile sound feedback for this checkbox.
    #[props(default = false)]
    pub sound_disabled: bool,

    /// Additional HTML attributes applied to the checkbox button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn Checkbox(props: CheckboxProps) -> Element {
    let icon_size = match props.size {
        CheckboxSize::Sm => "0.75rem",
        CheckboxSize::Md => "0.95rem",
        CheckboxSize::Lg => "1.125rem",
    };

    let effective_default = if props.indeterminate {
        CheckboxState::Indeterminate
    } else {
        props.default_checked
    };
    let mut uncontrolled_state = use_signal(move || effective_default);
    let is_indeterminate = match (props.checked)() {
        Some(state) => state == CheckboxState::Indeterminate,
        None => uncontrolled_state() == CheckboxState::Indeterminate,
    };

    let base = attributes!(button {
        class: Styles::dx_checkbox,
        "data-size": props.size.as_str(),
        "data-variant": props.variant.as_str(),
        "data-invalid": if props.invalid { "true" } else { "false" },
        "data-indeterminate": if is_indeterminate { "true" } else { "false" },
        aria_invalid: if props.invalid { Some("true") } else { None },
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let has_text_row = props.label.is_some() || props.description.is_some();

    let box_el = rsx! {
        Checkbox::Root {
            checked: props.checked,
            default_checked: effective_default,
            required: props.required,
            disabled: props.disabled,
            name: props.name,
            value: props.value,
            on_checked_change: {
                let cb = props.on_checked_change;
                let muted = props.sound_disabled;
                Callback::new(move |next: CheckboxState| {
                    uncontrolled_state.set(next);
                    if !muted {
                        play_sound(SoundEvent::Tick);
                    }
                    cb.call(next);
                })
            },
            attributes: merged,
            Checkbox::Indicator { class: Styles::dx_checkbox_indicator,
                if is_indeterminate {
                    Minus { size: icon_size }
                } else {
                    Check { size: icon_size }
                }
            }
        }
    };

    if has_text_row {
        rsx! {
            label {
                class: Styles::dx_checkbox_field,
                "data-card": if props.card { "true" } else { "false" },
                "data-disabled": if (props.disabled)() { "true" } else { "false" },
                "data-invalid": if props.invalid { "true" } else { "false" },
                {box_el}
                span { class: Styles::dx_checkbox_copy,
                    if let Some(lbl) = props.label {
                        span { class: Styles::dx_checkbox_label, "{lbl}" }
                    }
                    if let Some(desc) = props.description {
                        span { class: Styles::dx_checkbox_description, "{desc}" }
                    }
                }
            }
        }
    } else {
        box_el
    }
}
