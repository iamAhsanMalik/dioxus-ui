use dioxus::prelude::*;
use dioxus_primitives::Toolbar;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/toolbar/style.css")]
pub struct Styles;

#[component]
pub fn Toolbar(props: Toolbar::RootProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_toolbar,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Toolbar::Root {
            aria_label: props.aria_label,
            disabled: props.disabled,
            horizontal: props.horizontal,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn ToolbarButton(props: Toolbar::ButtonProps) -> Element {
    rsx! {
        Toolbar::Button {
            index: props.index,
            disabled: props.disabled,
            on_click: props.on_click,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ToolbarSeparator(props: Toolbar::SeparatorProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_toolbar_separator,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Toolbar::Separator {
            decorative: props.decorative,
            horizontal: props.horizontal,
            attributes: merged,
        }
    }
}

#[component]
pub fn ToolbarGroup(
    #[props(extends = GlobalAttributes)]
    #[props(extends = div)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_toolbar_group,
        role: "group",
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}
