use dioxus::prelude::*;
use dioxus_icons::lucide::X;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/input/style.css")]
pub struct Styles;

/// Visual variants for [`Input`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum InputVariant {
    #[default]
    Default,
    Outline,
    Filled,
    Ghost,
}

impl InputVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Filled => "filled",
            Self::Ghost => "ghost",
        }
    }
}

/// Size presets for [`Input`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum InputSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl InputSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[component]
pub fn Input(
    #[props(default)] variant: InputVariant,
    #[props(default)] size: InputSize,
    #[props(default = false)] invalid: bool,
    #[props(default)] clearable: bool,
    #[props(default)] on_clear: Option<EventHandler<()>>,
    #[props(default)] read_only: bool,
    #[props(default = VNode::empty())] leading: Element,
    #[props(default = VNode::empty())] trailing: Element,
    oninput: Option<EventHandler<FormEvent>>,
    onchange: Option<EventHandler<FormEvent>>,
    oninvalid: Option<EventHandler<FormEvent>>,
    onselect: Option<EventHandler<SelectionEvent>>,
    onselectionchange: Option<EventHandler<SelectionEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onfocusin: Option<EventHandler<FocusEvent>>,
    onfocusout: Option<EventHandler<FocusEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeypress: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onwheel: Option<EventHandler<WheelEvent>>,
    oncompositionstart: Option<EventHandler<CompositionEvent>>,
    oncompositionupdate: Option<EventHandler<CompositionEvent>>,
    oncompositionend: Option<EventHandler<CompositionEvent>>,
    oncopy: Option<EventHandler<ClipboardEvent>>,
    oncut: Option<EventHandler<ClipboardEvent>>,
    onpaste: Option<EventHandler<ClipboardEvent>>,
    #[props(extends=GlobalAttributes)]
    #[props(extends=input)]
    attributes: Vec<Attribute>,
) -> Element {
    let has_leading = leading != VNode::empty();
    let has_trailing = trailing != VNode::empty();
    let wrap_needed = clearable || has_leading || has_trailing;

    let base = attributes!(input {
        class: if wrap_needed {
            Styles::dx_input_inner
        } else {
            Styles::dx_input
        },
        "data-variant": variant.as_str(),
        "data-size": size.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    let input_el = rsx! {
        input {
            readonly: read_only,
            "data-invalid": invalid.then_some("true"),
            aria_invalid: invalid.then_some("true"),
            oninput: move |e| _ = oninput.map(|callback| callback(e)),
            onchange: move |e| _ = onchange.map(|callback| callback(e)),
            oninvalid: move |e| _ = oninvalid.map(|callback| callback(e)),
            onselect: move |e| _ = onselect.map(|callback| callback(e)),
            onselectionchange: move |e| _ = onselectionchange.map(|callback| callback(e)),
            onfocus: move |e| _ = onfocus.map(|callback| callback(e)),
            onblur: move |e| _ = onblur.map(|callback| callback(e)),
            onfocusin: move |e| _ = onfocusin.map(|callback| callback(e)),
            onfocusout: move |e| _ = onfocusout.map(|callback| callback(e)),
            onkeydown: move |e| _ = onkeydown.map(|callback| callback(e)),
            onkeypress: move |e| _ = onkeypress.map(|callback| callback(e)),
            onkeyup: move |e| _ = onkeyup.map(|callback| callback(e)),
            onwheel: move |e| _ = onwheel.map(|callback| callback(e)),
            oncompositionstart: move |e| _ = oncompositionstart.map(|callback| callback(e)),
            oncompositionupdate: move |e| _ = oncompositionupdate.map(|callback| callback(e)),
            oncompositionend: move |e| _ = oncompositionend.map(|callback| callback(e)),
            oncopy: move |e| _ = oncopy.map(|callback| callback(e)),
            oncut: move |e| _ = oncut.map(|callback| callback(e)),
            onpaste: move |e| _ = onpaste.map(|callback| callback(e)),
            ..merged,
        }
    };

    if wrap_needed {
        rsx! {
            div {
                class: Styles::dx_input_wrapper,
                "data-variant": variant.as_str(),
                "data-size": size.as_str(),
                "data-invalid": invalid.then_some("true"),
                if has_leading {
                    span { class: Styles::dx_input_leading, aria_hidden: "true", {leading} }
                }
                {input_el}
                if clearable {
                    button {
                        r#type: "button",
                        class: Styles::dx_input_clear,
                        aria_label: "Clear input",
                        onclick: move |_| {
                            if let Some(callback) = on_clear {
                                callback(());
                            }
                        },
                        X { size: "0.875rem" }
                    }
                }
                if has_trailing {
                    span { class: Styles::dx_input_trailing, aria_hidden: "true", {trailing} }
                }
            }
        }
    } else {
        input_el
    }
}
