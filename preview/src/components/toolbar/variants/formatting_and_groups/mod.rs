use dioxus::prelude::*;
use dioxus_components::Toolbar;

#[component]
fn FormatToggle(
    index: usize,
    active: bool,
    disabled: bool,
    on_click: Callback<()>,
    children: Element,
) -> Element {
    rsx! {
        Toolbar::Button {
            index,
            disabled,
            on_click,
            aria_pressed: if active { "true" } else { "false" },
            "data-state": if active { "on" } else { "off" },
            style: if active {
                "background: var(--primary-color-5); color: var(--secondary-color-1);"
            } else {
                ""
            },
            {children}
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut is_bold = use_signal(|| true);
    let mut is_italic = use_signal(|| false);
    let mut is_underline = use_signal(|| false);
    let mut is_strike = use_signal(|| false);
    let mut alignment = use_signal(|| "left".to_string());
    let mut horizontal = use_signal(|| true);
    let mut toolbar_disabled = use_signal(|| false);
    let mut action_log = use_signal(|| "Ready".to_string());

    let text_decoration = move || {
        let mut parts = Vec::new();
        if is_underline() {
            parts.push("underline");
        }
        if is_strike() {
            parts.push("line-through");
        }
        if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join(" ")
        }
    };

    let preview_style = format!(
        "text-align: {}; font-weight: {}; font-style: {}; text-decoration: {};",
        alignment(),
        if is_bold() { "700" } else { "400" },
        if is_italic() { "italic" } else { "normal" },
        text_decoration()
    );

    rsx! {
        div {
            id: "w3-toolbar-container",
            class: "flex w-full max-w-2xl flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",

            div { class: "flex flex-wrap items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Formatting & Grouped Actions" }
                div { class: "flex gap-2",
                    button {
                        id: "w3-toolbar-toggle-orientation",
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        onclick: move |_| horizontal.toggle(),
                        if horizontal() { "Switch to Vertical" } else { "Switch to Horizontal" }
                    }
                    button {
                        id: "w3-toolbar-toggle-disabled",
                        r#type: "button",
                        aria_pressed: if toolbar_disabled() { "true" } else { "false" },
                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        onclick: move |_| toolbar_disabled.toggle(),
                        if toolbar_disabled() { "Enable Toolbar" } else { "Disable Toolbar" }
                    }
                }
            }

            Toolbar::Root {
                aria_label: "Document formatting toolbar".to_string(),
                horizontal: horizontal(),
                disabled: toolbar_disabled(),
                Toolbar::Group {
                    FormatToggle {
                        index: 0usize,
                        active: is_bold(),
                        disabled: toolbar_disabled(),
                        on_click: move |_| {
                            is_bold.toggle();
                            action_log.set("Toggled Bold".to_string());
                        },
                        "Bold"
                    }
                    FormatToggle {
                        index: 1usize,
                        active: is_italic(),
                        disabled: toolbar_disabled(),
                        on_click: move |_| {
                            is_italic.toggle();
                            action_log.set("Toggled Italic".to_string());
                        },
                        "Italic"
                    }
                    FormatToggle {
                        index: 2usize,
                        active: is_underline(),
                        disabled: toolbar_disabled(),
                        on_click: move |_| {
                            is_underline.toggle();
                            action_log.set("Toggled Underline".to_string());
                        },
                        "Underline"
                    }
                    FormatToggle {
                        index: 3usize,
                        active: is_strike(),
                        disabled: toolbar_disabled(),
                        on_click: move |_| {
                            is_strike.toggle();
                            action_log.set("Toggled Strike".to_string());
                        },
                        "Strike"
                    }
                }
                Toolbar::Separator { horizontal: !horizontal() }
                Toolbar::Group {
                    FormatToggle {
                        index: 4usize,
                        active: alignment() == "left",
                        disabled: toolbar_disabled(),
                        on_click: move |_| {
                            alignment.set("left".to_string());
                            action_log.set("Aligned Left".to_string());
                        },
                        "Left"
                    }
                    FormatToggle {
                        index: 5usize,
                        active: alignment() == "center",
                        disabled: toolbar_disabled(),
                        on_click: move |_| {
                            alignment.set("center".to_string());
                            action_log.set("Aligned Center".to_string());
                        },
                        "Center"
                    }
                    FormatToggle {
                        index: 6usize,
                        active: alignment() == "right",
                        disabled: toolbar_disabled(),
                        on_click: move |_| {
                            alignment.set("right".to_string());
                            action_log.set("Aligned Right".to_string());
                        },
                        "Right"
                    }
                }
                Toolbar::Separator { horizontal: !horizontal() }
                Toolbar::Group {
                    Toolbar::Button {
                        index: 7usize,
                        disabled: true,
                        on_click: move |_| {},
                        "Undo"
                    }
                    Toolbar::Button {
                        index: 8usize,
                        disabled: toolbar_disabled(),
                        on_click: move |_| {
                            is_bold.set(false);
                            is_italic.set(false);
                            is_underline.set(false);
                            is_strike.set(false);
                            alignment.set("left".to_string());
                            action_log.set("Cleared formatting".to_string());
                        },
                        "Clear"
                    }
                }
            }

            p {
                id: "w3-toolbar-preview",
                class: "m-0 rounded-lg border border-border bg-surface p-4 text-sm leading-relaxed text-foreground",
                style: "{preview_style}",
                "Use grouped controls and separators to toggle text formatting and alignment with keyboard roving focus."
            }

            span {
                id: "w3-toolbar-status",
                role: "status",
                class: "text-xs text-foreground-subtle",
                "Status: {action_log()}"
            }
        }
    }
}
