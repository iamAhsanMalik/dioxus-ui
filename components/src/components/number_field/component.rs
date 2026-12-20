use dioxus::prelude::*;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, NumberField as NumberFieldPrimitive,
};

#[css_module("/src/components/number_field/style.css")]
pub struct Styles;

/// Size preset for [`NumberField()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberFieldSize {
    /// Compact control height.
    Sm,
    /// Standard control height (default).
    #[default]
    Md,
    /// Spacious touch-friendly height.
    Lg,
}

impl NumberFieldSize {
    fn as_str(self) -> &'static str {
        match self {
            NumberFieldSize::Sm => "sm",
            NumberFieldSize::Md => "md",
            NumberFieldSize::Lg => "lg",
        }
    }
}

/// Visual surface style for [`NumberField()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberFieldVariant {
    /// Standard bordered surface (default).
    #[default]
    Default,
    /// Strong outline style.
    Outline,
    /// Soft filled style without border.
    Filled,
    /// Minimal ghost style.
    Ghost,
}

impl NumberFieldVariant {
    fn as_str(self) -> &'static str {
        match self {
            NumberFieldVariant::Default => "default",
            NumberFieldVariant::Outline => "outline",
            NumberFieldVariant::Filled => "filled",
            NumberFieldVariant::Ghost => "ghost",
        }
    }
}

/// Stepper button layout for [`NumberField()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberFieldStepperLayout {
    /// `- [input] +` horizontal split buttons (default).
    #[default]
    Split,
    /// Compact right-stacked up/down stepper column.
    Stacked,
    /// Input-only layout without visual stepper buttons.
    None,
}

impl NumberFieldStepperLayout {
    fn as_str(self) -> &'static str {
        match self {
            NumberFieldStepperLayout::Split => "split",
            NumberFieldStepperLayout::Stacked => "stacked",
            NumberFieldStepperLayout::None => "none",
        }
    }
}

/// Props for the styled [`NumberField()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct NumberFieldProps {
    /// Optional DOM id.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Controlled numeric value.
    #[props(default)]
    pub value: ReadSignal<Option<Option<f64>>>,

    /// Default value when uncontrolled.
    #[props(default)]
    pub default_value: Option<f64>,

    /// Callback fired when value changes.
    #[props(default)]
    pub on_value_change: Callback<Option<f64>>,

    /// Minimum allowed value.
    #[props(default)]
    pub min: Option<f64>,

    /// Maximum allowed value.
    #[props(default)]
    pub max: Option<f64>,

    /// Step increment for arrows/buttons.
    #[props(default = 1.0)]
    pub step: f64,

    /// Step increment for PageUp / PageDown or Shift+Arrow.
    #[props(default = 10.0)]
    pub large_step: f64,

    /// Disable input and buttons.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Make input read-only.
    #[props(default)]
    pub read_only: ReadSignal<bool>,

    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: NumberFieldSize,

    /// Surface style (`Default`, `Outline`, `Filled`, `Ghost`).
    #[props(default)]
    pub variant: NumberFieldVariant,

    /// Stepper layout (`Split`, `Stacked`, `None`).
    #[props(default)]
    pub stepper_layout: NumberFieldStepperLayout,

    /// Mark the field invalid (`aria-invalid="true"`).
    #[props(default)]
    pub invalid: bool,

    /// Expand field to 100% container width.
    #[props(default)]
    pub full_width: bool,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child slots (`NumberFieldGroup`, `NumberFieldInput`, etc.).
    pub children: Element,
}

#[component]
pub fn NumberField(props: NumberFieldProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_number_field,
        "data-size": props.size.as_str(),
        "data-variant": props.variant.as_str(),
        "data-layout": props.stepper_layout.as_str(),
        "data-invalid": if props.invalid { "true" } else { "false" },
        "data-full-width": if props.full_width { "true" } else { "false" },
        aria_invalid: if props.invalid { Some("true") } else { None },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        NumberFieldPrimitive::Root {
            id: props.id,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            min: props.min,
            max: props.max,
            step: props.step,
            large_step: props.large_step,
            disabled: props.disabled,
            read_only: props.read_only,
            invalid: props.invalid,
            attributes: merged,
            {props.children}
        }
    }
}

/// Group container inside [`NumberField()`] supporting optional `prefix` & `suffix` (e.g. `"$"`, `"RM"`, `"%"`, `"kg"`).
#[derive(Props, Clone, PartialEq)]
pub struct NumberFieldGroupProps {
    /// Optional non-interactive leading unit/currency symbol (`aria-hidden="true"`).
    #[props(default)]
    pub prefix: Option<String>,

    /// Optional non-interactive trailing unit/currency symbol (`aria-hidden="true"`).
    #[props(default)]
    pub suffix: Option<String>,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Inner controls.
    pub children: Element,
}

#[component]
pub fn NumberFieldGroup(props: NumberFieldGroupProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_number_field_group,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        NumberFieldPrimitive::Group {
            attributes: merged,
            if let Some(p) = props.prefix {
                span { class: Styles::dx_number_field_affix, aria_hidden: "true", "{p}" }
            }
            {props.children}
            if let Some(s) = props.suffix {
                span { class: Styles::dx_number_field_affix, aria_hidden: "true", "{s}" }
            }
        }
    }
}

#[component]
pub fn NumberFieldInput(props: NumberFieldPrimitive::InputProps) -> Element {
    rsx! {
        NumberFieldPrimitive::Input {
            class: Styles::dx_number_field_input,
            placeholder: props.placeholder,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn NumberFieldDecrement(props: NumberFieldPrimitive::DecrementProps) -> Element {
    rsx! {
        NumberFieldPrimitive::Decrement {
            class: Styles::dx_number_field_button,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NumberFieldIncrement(props: NumberFieldPrimitive::IncrementProps) -> Element {
    rsx! {
        NumberFieldPrimitive::Increment {
            class: Styles::dx_number_field_button,
            attributes: props.attributes,
            {props.children}
        }
    }
}
