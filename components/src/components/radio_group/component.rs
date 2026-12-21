use dioxus::prelude::*;
use dioxus_primitives::Sound::{play_sound, SoundEvent};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes, RadioGroup};

#[css_module("/src/components/radio_group/style.css")]
pub struct Styles;

/// Visual layout variant for [`RadioGroup()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum RadioGroupVariant {
    /// Standard radio circle list (default).
    #[default]
    Default,
    /// Full bordered selectable option cards (ideal for plans, shipping tiers, payment options).
    Card,
    /// Joined horizontal segmented control (ideal for 2–5 short exclusive options).
    Segmented,
}

impl RadioGroupVariant {
    fn as_str(self) -> &'static str {
        match self {
            RadioGroupVariant::Default => "default",
            RadioGroupVariant::Card => "card",
            RadioGroupVariant::Segmented => "segmented",
        }
    }
}

/// Size preset for [`RadioGroup()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum RadioGroupSize {
    /// Compact spacing & typography.
    Sm,
    /// Standard spacing & typography (default).
    #[default]
    Md,
    /// Spacious touch-friendly layout.
    Lg,
}

impl RadioGroupSize {
    fn as_str(self) -> &'static str {
        match self {
            RadioGroupSize::Sm => "sm",
            RadioGroupSize::Md => "md",
            RadioGroupSize::Lg => "lg",
        }
    }
}

/// Props for the styled [`RadioGroup()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RadioGroupProps {
    /// Controlled selected value.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,

    /// Default selected value when uncontrolled.
    #[props(default)]
    pub default_value: String,

    /// Callback fired when the selected value changes.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Disable the entire radio group.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Mark the group as required for form validation.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// Optional form field name.
    #[props(default)]
    pub name: ReadSignal<String>,

    /// Arrange radio items horizontally.
    #[props(default)]
    pub horizontal: ReadSignal<bool>,

    /// Wrap arrow-key navigation from last item back to first.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    /// Visual variant (`Default`, `Card`, `Segmented`).
    #[props(default)]
    pub variant: RadioGroupVariant,

    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: RadioGroupSize,

    /// Mark group invalid (`aria-invalid="true"`).
    #[props(default)]
    pub invalid: bool,

    /// Suppress tactile sound feedback for this radio group.
    #[props(default = false)]
    pub sound_disabled: bool,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Radio items.
    pub children: Element,
}

#[component]
pub fn RadioGroup(props: RadioGroupProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_radio_group,
        "data-variant": props.variant.as_str(),
        "data-size": props.size.as_str(),
        "data-invalid": if props.invalid { "true" } else { "false" },
        aria_invalid: if props.invalid { Some("true") } else { None },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        RadioGroup::Root {
            value: props.value,
            default_value: props.default_value,
            on_value_change: {
                let cb = props.on_value_change;
                let muted = props.sound_disabled;
                Callback::new(move |next: String| {
                    if !muted {
                        play_sound(SoundEvent::Tick);
                    }
                    cb.call(next);
                })
            },
            disabled: props.disabled,
            required: props.required,
            name: props.name,
            horizontal: props.horizontal,
            roving_loop: props.roving_loop,
            attributes: merged,
            {props.children}
        }
    }
}

/// Props for the styled [`RadioItem()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RadioItemProps {
    /// Option value emitted on selection.
    pub value: String,

    /// Index used by roving tabindex navigation.
    pub index: ReadSignal<usize>,

    /// Disable this option individually.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional helper description rendered beneath the label (ideal in `Card` variant).
    #[props(default)]
    pub description: Option<String>,

    /// Optional trailing badge text (e.g. `"Popular"`, `"Free"`).
    #[props(default)]
    pub badge: Option<String>,

    /// Optional leading icon rendered next to the option label.
    #[props(default)]
    pub icon: Option<Element>,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Primary label content.
    pub children: Element,
}

#[component]
pub fn RadioItem(props: RadioItemProps) -> Element {
    let has_rich = props.description.is_some() || props.badge.is_some() || props.icon.is_some();

    rsx! {
        RadioGroup::Item {
            class: Styles::dx_radio_item.to_string(),
            value: props.value,
            index: props.index,
            disabled: props.disabled,
            attributes: props.attributes,
            if has_rich {
                span { class: Styles::dx_radio_item_rich,
                    if let Some(icon_el) = props.icon {
                        span { class: Styles::dx_radio_item_icon, aria_hidden: "true", {icon_el} }
                    }
                    span { class: Styles::dx_radio_item_copy,
                        span { class: Styles::dx_radio_item_label, {props.children} }
                        if let Some(desc) = props.description {
                            span { class: Styles::dx_radio_item_desc, "{desc}" }
                        }
                    }
                    if let Some(b) = props.badge {
                        span { class: Styles::dx_radio_item_badge, "{b}" }
                    }
                }
            } else {
                {props.children}
            }
        }
    }
}
