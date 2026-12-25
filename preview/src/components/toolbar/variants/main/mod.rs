use dioxus::prelude::*;
use dioxus_components::Toolbar;

#[component]
fn ToggleToolbarButton(
    index: usize,
    is_on: bool,
    on_click: Callback<()>,
    children: Element,
) -> Element {
    rsx! {
        Toolbar::Button {
            index,
            on_click,
            "data-state": if is_on { "on" } else { "off" },
            background: if is_on { "var(--light, var(--primary-color-5)) var(--dark, var(--primary-color-6))" } else { "" },
            color: if is_on { "var(--secondary-color-1)" } else { "" },
            {children}
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut is_bold = use_signal(|| false);
    let mut is_italic = use_signal(|| false);
    let mut is_underline = use_signal(|| false);
    let mut text_align = use_signal(|| "left".to_string());

    let mut active_styles = Vec::new();
    if is_bold() {
        active_styles.push("Bold");
    }
    if is_italic() {
        active_styles.push("Italic");
    }
    if is_underline() {
        active_styles.push("Underline");
    }
    let style_summary = if active_styles.is_empty() {
        "Regular".to_string()
    } else {
        active_styles.join(" + ")
    };

    rsx! {
        div {
            class: "dx-toolbar-demo w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 34rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-sm font-semibold text-foreground", "Rich Text Formatting" }
                span { class: "font-mono text-xs text-foreground-subtle",
                    "Tab → ArrowLeft / ArrowRight"
                }
            }

            // Preserves Playwright toolbar.spec.ts: Bold MUST be first focusable button in frame
            Toolbar::Root { aria_label: "Text formatting",
                Toolbar::Group {
                    ToggleToolbarButton {
                        index: 0usize,
                        is_on: is_bold(),
                        on_click: move |_| is_bold.toggle(),
                        "Bold"
                    }
                    ToggleToolbarButton {
                        index: 1usize,
                        is_on: is_italic(),
                        on_click: move |_| is_italic.toggle(),
                        "Italic"
                    }
                    ToggleToolbarButton {
                        index: 2usize,
                        is_on: is_underline(),
                        on_click: move |_| is_underline.toggle(),
                        "Underline"
                    }
                }
                Toolbar::Separator {}
                Toolbar::Group {
                    ToggleToolbarButton {
                        index: 3usize,
                        is_on: text_align() == "left",
                        on_click: move |_| text_align.set("left".to_string()),
                        "Align Left"
                    }
                    ToggleToolbarButton {
                        index: 4usize,
                        is_on: text_align() == "center",
                        on_click: move |_| text_align.set("center".to_string()),
                        "Align Center"
                    }
                    ToggleToolbarButton {
                        index: 5usize,
                        is_on: text_align() == "right",
                        on_click: move |_| text_align.set("right".to_string()),
                        "Align Right"
                    }
                }
            }

            p {
                class: "m-0 min-h-20 rounded-lg border border-border bg-surface-subtle p-4 text-sm leading-relaxed text-foreground",
                text_align: "{text_align}",
                font_weight: if is_bold() { "bold" } else { "normal" },
                font_style: if is_italic() { "italic" } else { "normal" },
                text_decoration: if is_underline() { "underline" } else { "none" },
                "This is a sample text that will be formatted according to the toolbar buttons you click. Try clicking the buttons above to see how the text formatting changes."
            }

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "font-mono text-xs text-foreground-muted", "Style: {style_summary}" }
                span { class: "font-mono text-xs text-foreground-muted", "Align: {text_align}" }
            }
        }
    }
}
