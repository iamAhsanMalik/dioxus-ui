use dioxus::prelude::*;
use dioxus_icons::lucide::X;

#[css_module("/src/components/textarea/style.css")]
pub struct Styles;

#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum TextareaVariant {
    #[default]
    Default,
    Fade,
    Outline,
    Ghost,
}

impl TextareaVariant {
    pub fn class(&self) -> &'static str {
        match self {
            TextareaVariant::Default => "default",
            TextareaVariant::Fade => "fade",
            TextareaVariant::Outline => "outline",
            TextareaVariant::Ghost => "ghost",
        }
    }
}

/// Size preset for [`Textarea()`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
pub enum TextareaSize {
    /// Compact padding & text.
    Sm,
    /// Standard padding & text (default).
    #[default]
    Md,
    /// Generous padding & text.
    Lg,
}

impl TextareaSize {
    fn as_str(self) -> &'static str {
        match self {
            TextareaSize::Sm => "sm",
            TextareaSize::Md => "md",
            TextareaSize::Lg => "lg",
        }
    }
}

/// CSS resize handle behavior for [`Textarea()`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
pub enum TextareaResize {
    /// Vertical resize only (default).
    #[default]
    Vertical,
    /// Lock resize handle.
    None,
    /// Resize both horizontally and vertically.
    Both,
    /// Horizontal resize only.
    Horizontal,
}

impl TextareaResize {
    fn as_str(self) -> &'static str {
        match self {
            TextareaResize::Vertical => "vertical",
            TextareaResize::None => "none",
            TextareaResize::Both => "both",
            TextareaResize::Horizontal => "horizontal",
        }
    }
}

#[component]
pub fn Textarea(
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
    oncompositionstart: Option<EventHandler<CompositionEvent>>,
    oncompositionupdate: Option<EventHandler<CompositionEvent>>,
    oncompositionend: Option<EventHandler<CompositionEvent>>,
    oncopy: Option<EventHandler<ClipboardEvent>>,
    oncut: Option<EventHandler<ClipboardEvent>>,
    onpaste: Option<EventHandler<ClipboardEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(default)] variant: TextareaVariant,
    #[props(default)] size: TextareaSize,
    #[props(default)] resize: TextareaResize,
    #[props(default)] auto_grow: bool,
    #[props(default)] invalid: bool,
    #[props(default)] loading: bool,
    #[props(default)] max_length: Option<usize>,
    #[props(default)] current_length: Option<usize>,
    #[props(default)] show_count: bool,
    #[props(default)] clearable: bool,
    #[props(default)] on_clear: Option<Callback<()>>,
    #[props(default)] footer: Option<Element>,
    #[props(extends=GlobalAttributes)]
    #[props(extends=textarea)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut tracked_len = use_signal(|| 0usize);
    let len = current_length.unwrap_or_else(&*tracked_len);
    let is_near_limit = max_length
        .is_some_and(|m| m > 0 && len.saturating_mul(100) >= m.saturating_mul(85) && len <= m);
    let is_over_limit = max_length.is_some_and(|m| len > m);
    let wrap_needed = show_count || clearable || loading || footer.is_some();

    let field_el = rsx! {
        textarea {
            class: Styles::dx_textarea,
            "data-slot": "textarea",
            "data-style": variant.class(),
            "data-variant": variant.class(),
            "data-size": size.as_str(),
            "data-resize": resize.as_str(),
            "data-auto-grow": if auto_grow { "true" } else { "false" },
            "data-invalid": if invalid || is_over_limit { "true" } else { "false" },
            "data-loading": if loading { "true" } else { "false" },
            aria_invalid: if invalid || is_over_limit { Some("true") } else { None },
            aria_busy: if loading { Some("true") } else { None },
            maxlength: max_length.map(|m| m.to_string()),
            oninput: move |e| {
                tracked_len.set(e.value().chars().count());
                if let Some(callback) = oninput {
                    callback(e);
                }
            },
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
            oncompositionstart: move |e| _ = oncompositionstart.map(|callback| callback(e)),
            oncompositionupdate: move |e| _ = oncompositionupdate.map(|callback| callback(e)),
            oncompositionend: move |e| _ = oncompositionend.map(|callback| callback(e)),
            oncopy: move |e| _ = oncopy.map(|callback| callback(e)),
            oncut: move |e| _ = oncut.map(|callback| callback(e)),
            onpaste: move |e| _ = onpaste.map(|callback| callback(e)),
            onmounted: move |e| _ = onmounted.map(|callback| callback(e)),
            ..attributes,
            {children}
        }
    };

    if wrap_needed {
        rsx! {
            div {
                class: Styles::dx_textarea_wrap,
                "data-style": variant.class(),
                "data-variant": variant.class(),
                "data-invalid": if invalid || is_over_limit { "true" } else { "false" },
                "data-loading": if loading { "true" } else { "false" },
                div { class: Styles::dx_textarea_inner,
                    {field_el}
                    if clearable && len > 0 && !loading {
                        button {
                            r#type: "button",
                            class: Styles::dx_textarea_clear,
                            aria_label: "Clear text",
                            onclick: move |_| {
                                tracked_len.set(0);
                                if let Some(cb) = &on_clear {
                                    cb.call(());
                                }
                            },
                            X { size: "0.875rem" }
                        }
                    }
                    if loading {
                        span { class: Styles::dx_textarea_spinner, role: "status", aria_label: "Loading" }
                    }
                }
                if footer.is_some() || show_count {
                    div { class: Styles::dx_textarea_footer,
                        div { class: Styles::dx_textarea_footer_slot,
                            if let Some(f) = footer {
                                {f}
                            }
                        }
                        if show_count {
                            span {
                                class: Styles::dx_textarea_count,
                                "data-state": if is_over_limit { "error" } else if is_near_limit { "warning" } else { "normal" },
                                aria_live: "polite",
                                if let Some(max) = max_length {
                                    "{len} / {max}"
                                } else {
                                    "{len}"
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        field_el
    }
}
