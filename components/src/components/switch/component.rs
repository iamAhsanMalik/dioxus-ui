use dioxus::prelude::*;
use dioxus_primitives::{
    dioxus_attributes::attributes,
    merge_attributes,
    Sound::{play_sound, SoundEvent},
    Switch,
};

#[css_module("/src/components/switch/style.css")]
pub struct Styles;

/// Size preset for [`Switch()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitchSize {
    /// Compact switch (`32×18px`).
    Sm,
    /// Standard switch (`44×24px`, default).
    #[default]
    Md,
    /// Large touch-friendly switch (`54×30px`).
    Lg,
}

impl SwitchSize {
    fn as_str(self) -> &'static str {
        match self {
            SwitchSize::Sm => "sm",
            SwitchSize::Md => "md",
            SwitchSize::Lg => "lg",
        }
    }
}

/// Semantic color variant for [`Switch()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitchVariant {
    /// Primary theme accent (default).
    #[default]
    Default,
    /// Positive / active green accent.
    Success,
    /// Caution / amber accent.
    Warning,
    /// Destructive / danger red accent.
    Danger,
    /// Informational blue accent.
    Info,
}

impl SwitchVariant {
    fn as_str(self) -> &'static str {
        match self {
            SwitchVariant::Default => "default",
            SwitchVariant::Success => "success",
            SwitchVariant::Warning => "warning",
            SwitchVariant::Danger => "danger",
            SwitchVariant::Info => "info",
        }
    }
}

/// Placement of the optional text label relative to the switch track.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitchLabelPosition {
    /// Label placed to the right of the switch (default).
    #[default]
    Right,
    /// Label placed to the left (great for settings rows).
    Left,
}

impl SwitchLabelPosition {
    fn as_str(self) -> &'static str {
        match self {
            SwitchLabelPosition::Right => "right",
            SwitchLabelPosition::Left => "left",
        }
    }
}

/// Props for the styled [`Switch()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct SwitchProps {
    /// Controlled checked state.
    #[props(default)]
    pub checked: ReadSignal<Option<bool>>,

    /// Initial checked state when uncontrolled.
    #[props(default)]
    pub default_checked: bool,

    /// Whether the switch is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether the switch is required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// Optional form field name.
    #[props(default)]
    pub name: ReadSignal<String>,

    /// Optional form field value.
    #[props(default = ReadSignal::new(Signal::new("on".to_string())))]
    pub value: ReadSignal<String>,

    /// Callback fired when the checked state changes.
    #[props(default)]
    pub on_checked_change: Callback<bool>,

    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: SwitchSize,

    /// Semantic accent variant (`Default`, `Success`, `Warning`, `Danger`, `Info`).
    #[props(default)]
    pub variant: SwitchVariant,

    /// Show an inline spinner inside the thumb and block clicks while toggling async state.
    #[props(default)]
    pub loading: bool,

    /// Optional icon rendered inside the thumb when checked (e.g. Sun / Lock / Volume2).
    #[props(default)]
    pub thumb_icon_on: Option<Element>,

    /// Optional icon rendered inside the thumb when unchecked (e.g. Moon / Unlock / VolumeX).
    #[props(default)]
    pub thumb_icon_off: Option<Element>,

    /// Optional short text label rendered inside the track when ON (e.g. `"ON"`).
    #[props(default)]
    pub label_on: Option<String>,

    /// Optional short text label rendered inside the track when OFF (e.g. `"OFF"`).
    #[props(default)]
    pub label_off: Option<String>,

    /// Optional accessible label rendered next to the switch (creates a full-row clickable target).
    #[props(default)]
    pub label: Option<String>,

    /// Optional helper description rendered beneath `label`.
    #[props(default)]
    pub description: Option<String>,

    /// Label placement (`Right` or `Left`).
    #[props(default)]
    pub label_position: SwitchLabelPosition,

    /// Suppress tactile sound feedback for this switch.
    #[props(default = false)]
    pub sound_disabled: bool,

    /// Additional HTML attributes applied to the switch button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn Switch(props: SwitchProps) -> Element {
    let is_disabled = (props.disabled)() || props.loading;
    let base = attributes!(button {
        class: Styles::dx_switch,
        "data-size": props.size.as_str(),
        "data-variant": props.variant.as_str(),
        "data-loading": if props.loading { "true" } else { "false" },
        aria_busy: if props.loading { Some("true") } else { None },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    let has_track_labels = props.label_on.is_some() || props.label_off.is_some();
    let has_text_row = props.label.is_some() || props.description.is_some();

    let switch_el = rsx! {
        Switch::Root {
            checked: props.checked,
            default_checked: props.default_checked,
            disabled: is_disabled,
            required: props.required,
            name: props.name,
            value: props.value,
            on_checked_change: {
                let cb = props.on_checked_change;
                let muted = props.sound_disabled;
                Callback::new(move |next: bool| {
                    if !muted {
                        play_sound(if next { SoundEvent::ToggleOn } else { SoundEvent::ToggleOff });
                    }
                    cb.call(next);
                })
            },
            attributes: merged,
            if has_track_labels {
                span { class: Styles::dx_switch_track_labels, aria_hidden: "true",
                    if let Some(on_txt) = props.label_on {
                        span { class: Styles::dx_switch_track_on, "{on_txt}" }
                    }
                    if let Some(off_txt) = props.label_off {
                        span { class: Styles::dx_switch_track_off, "{off_txt}" }
                    }
                }
            }
            Switch::Thumb { class: Styles::dx_switch_thumb,
                if props.loading {
                    span { class: Styles::dx_switch_spinner, aria_hidden: "true" }
                } else {
                    if let Some(icon_on) = props.thumb_icon_on {
                        span { class: Styles::dx_switch_thumb_on, aria_hidden: "true", {icon_on} }
                    }
                    if let Some(icon_off) = props.thumb_icon_off {
                        span { class: Styles::dx_switch_thumb_off, aria_hidden: "true", {icon_off} }
                    }
                }
            }
        }
    };

    if has_text_row {
        rsx! {
            label {
                class: Styles::dx_switch_field,
                "data-label-position": props.label_position.as_str(),
                "data-disabled": if is_disabled { "true" } else { "false" },
                {switch_el}
                span { class: Styles::dx_switch_copy,
                    if let Some(lbl) = props.label {
                        span { class: Styles::dx_switch_label, "{lbl}" }
                    }
                    if let Some(desc) = props.description {
                        span { class: Styles::dx_switch_description, "{desc}" }
                    }
                }
            }
        }
    } else {
        switch_el
    }
}
