use dioxus::prelude::*;
use dioxus_primitives::Kbd as KbdPrimitive;

#[css_module("/src/components/kbd/style.css")]
pub struct Styles;

/// Size presets for [`Kbd`] and [`KbdGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KbdSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl KbdSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[component]
pub fn Kbd(
    #[props(default)] size: KbdSize,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        KbdPrimitive::Root {
            class: Styles::dx_kbd,
            "data-size": size.as_str(),
            attributes,
            {children}
        }
    }
}

#[component]
pub fn KbdGroup(
    #[props(default)] size: KbdSize,
    #[props(default)] separator: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let sep_style = separator.as_deref().map(|s| {
        format!(
            "--dx-kbd-separator: \"{}\";",
            s.replace('\\', "\\\\").replace('"', "\\\"")
        )
    });
    rsx! {
        KbdPrimitive::Group {
            class: Styles::dx_kbd_group,
            "data-size": size.as_str(),
            "data-has-separator": separator.is_some().then_some("true"),
            style: sep_style,
            attributes,
            {children}
        }
    }
}
