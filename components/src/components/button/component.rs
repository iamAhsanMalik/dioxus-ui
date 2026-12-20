use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;
use dioxus_primitives::Sound::{play_sound, SoundEvent};

#[css_module("/src/components/button/style.css")]
pub struct Styles;

#[derive(Copy, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

impl ButtonVariant {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonVariant::Primary => "primary",
            ButtonVariant::Secondary => "secondary",
            ButtonVariant::Destructive => "destructive",
            ButtonVariant::Outline => "outline",
            ButtonVariant::Ghost => "ghost",
            ButtonVariant::Link => "link",
        }
    }
}

#[derive(Copy, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

impl ButtonSize {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonSize::Xs => "xs",
            ButtonSize::Sm => "sm",
            ButtonSize::Default => "default",
            ButtonSize::Lg => "lg",
            ButtonSize::Icon => "icon",
            ButtonSize::IconXs => "icon-xs",
            ButtonSize::IconSm => "icon-sm",
            ButtonSize::IconLg => "icon-lg",
        }
    }
}

/// Placement of the loading spinner inside [`Button`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum SpinnerPosition {
    #[default]
    Left,
    Right,
}

/// Orientation for [`ButtonGroup`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl ButtonGroupOrientation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] loading: ReadSignal<bool>,
    #[props(default)] loading_text: Option<String>,
    #[props(default)] spinner_position: SpinnerPosition,
    #[props(default = false)] full_width: bool,
    #[props(default = false)] pill: bool,
    #[props(default)] sound: Option<SoundEvent>,
    #[props(default = false)] sound_disabled: bool,
    #[props(extends=GlobalAttributes)]
    #[props(extends=button)]
    attributes: Vec<Attribute>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onmouseup: Option<EventHandler<MouseEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    children: Element,
) -> Element {
    let is_loading = loading();
    let base = attributes!(button {
        r#type: "button",
        class: Styles::dx_button,
        "data-style": variant.class(),
        "data-size": size.class(),
        "data-loading": is_loading.then_some("true"),
        "data-full-width": full_width.then_some("true"),
        "data-pill": pill.then_some("true"),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        button {
            disabled: is_loading,
            aria_busy: is_loading.then_some("true"),
            onclick: move |event| {
                if !loading() {
                    if let Some(f) = &onclick {
                        f.call(event);
                    }
                }
            },
            onpointerdown: move |event| {
                let is_secondary = event
                    .trigger_button()
                    .is_some_and(|b| b != dioxus::html::input_data::MouseButton::Primary);
                if !loading() && !sound_disabled && !is_secondary {
                    play_sound(sound.unwrap_or(SoundEvent::Tick));
                }
            },
            onmousedown: move |event| {
                if !loading() {
                    if let Some(f) = &onmousedown {
                        f.call(event);
                    }
                }
            },
            onmouseup: move |event| {
                if !loading() {
                    if let Some(f) = &onmouseup {
                        f.call(event);
                    }
                }
            },
            onkeydown: move |event| {
                if !loading() {
                    if let Some(f) = &onkeydown {
                        f.call(event);
                    }
                }
            },
            ..merged,
            if is_loading && spinner_position == SpinnerPosition::Left {
                span { class: Styles::dx_button_spinner, aria_hidden: "true" }
            }
            if is_loading {
                if let Some(txt) = loading_text {
                    span { "{txt}" }
                } else {
                    {children}
                }
            } else {
                {children}
            }
            if is_loading && spinner_position == SpinnerPosition::Right {
                span { class: Styles::dx_button_spinner, aria_hidden: "true" }
            }
        }
    }
}

/// Attached horizontal or vertical group of [`Button`]s with unified outer corners.
#[component]
pub fn ButtonGroup(
    #[props(default)] orientation: ButtonGroupOrientation,
    #[props(default = false)] attached: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        role: "group",
        class: Styles::dx_button_group,
        "data-orientation": orientation.as_str(),
        "data-attached": attached.then_some("true"),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Primary action button paired with an attached dropdown trigger button (e.g. Save / Save As, Play / Open Stream).
#[component]
pub fn SplitButton(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] loading: ReadSignal<bool>,
    #[props(default = false)] sound_disabled: bool,
    #[props(default = false)] expanded: bool,
    #[props(default = "More options".to_string())] trigger_aria_label: String,
    #[props(default)] on_action: Callback<MouseEvent>,
    #[props(default)] on_toggle: Callback<MouseEvent>,
    #[props(default)] trigger_icon: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        role: "group",
        class: Styles::dx_button_group,
        "data-orientation": "horizontal",
        "data-attached": "true",
        "data-split-button": "true",
    });
    let merged = merge_attributes(vec![base, attributes]);
    let caret = trigger_icon.unwrap_or_else(|| rsx! { ChevronDown { size: "14px" } });

    rsx! {
        div { ..merged,
            Button {
                variant,
                size,
                loading,
                sound_disabled,
                onclick: move |e| on_action.call(e),
                {children}
            }
            Button {
                variant,
                size,
                loading,
                sound_disabled,
                aria_label: "{trigger_aria_label}",
                aria_haspopup: "menu",
                aria_expanded: if expanded { "true" } else { "false" },
                "data-split-trigger": "true",
                onclick: move |e| on_toggle.call(e),
                {caret}
            }
        }
    }
}
