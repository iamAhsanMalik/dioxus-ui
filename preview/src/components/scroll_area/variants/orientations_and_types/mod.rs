use dioxus::prelude::*;
use dioxus_components::scroll_area::{ScrollArea, ScrollDirection, ScrollType};

const ROWS: usize = 16;
const COLS: usize = 8;

#[component]
pub fn Demo() -> Element {
    let mut direction = use_signal(|| ScrollDirection::Both);
    let mut scroll_type = use_signal(|| ScrollType::Auto);
    let mut always_show = use_signal(|| false);

    let dir_name = match direction() {
        ScrollDirection::Vertical => "Vertical",
        ScrollDirection::Horizontal => "Horizontal",
        ScrollDirection::Both => "Both",
    };
    let type_name = match scroll_type() {
        ScrollType::Auto => "Auto",
        ScrollType::Always => "Always",
        ScrollType::Hidden => "Hidden",
    };

    rsx! {
        div {
            id: "w3-scroll-area-root",
            class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "Scroll Orientations & Scroll Types"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Toggle ScrollDirection and Wave 1 ScrollType re-exports on a matrix viewport."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{dir_name} · {type_name}"
                }
            }

            div { class: "mb-4 flex flex-wrap items-center justify-between gap-3",
                div { class: "flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-1",
                    for (opt, lbl) in [
                        (ScrollDirection::Vertical, "Vertical"),
                        (ScrollDirection::Horizontal, "Horizontal"),
                        (ScrollDirection::Both, "Both"),
                    ] {
                        button {
                            r#type: "button",
                            class: if direction() == opt { "rounded-md bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                            onclick: move |_| direction.set(opt),
                            "{lbl}"
                        }
                    }
                }

                div { class: "flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-1",
                    for (opt, lbl) in [
                        (ScrollType::Auto, "Auto"),
                        (ScrollType::Always, "Always"),
                        (ScrollType::Hidden, "Hidden"),
                    ] {
                        button {
                            r#type: "button",
                            class: if scroll_type() == opt { "rounded-md bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                            onclick: move |_| scroll_type.set(opt),
                            "{lbl}"
                        }
                    }
                }
            }

            div { class: "mb-3 flex items-center gap-2",
                input {
                    id: "w3-scroll-area-always",
                    r#type: "checkbox",
                    checked: always_show(),
                    onchange: move |evt| always_show.set(evt.checked()),
                }
                label {
                    r#for: "w3-scroll-area-always",
                    class: "text-xs text-foreground-muted",
                    "always_show_scrollbars (adds persistent scrollbar styling class)"
                }
            }

            ScrollArea {
                id: "w3-scroll-area-viewport",
                class: "w-full rounded-lg border border-border bg-surface-subtle",
                height: "14rem",
                direction: direction(),
                scroll_type: scroll_type(),
                always_show_scrollbars: always_show(),
                tabindex: "0",
                div {
                    class: "p-3",
                    style: "width: 48rem;",
                    div { class: "grid gap-2",
                        style: "grid-template-columns: repeat(8, minmax(5.5rem, 1fr));",
                        for col in 1..=COLS {
                            div { class: "rounded bg-surface px-2 py-1 text-[11px] font-semibold text-foreground border border-border",
                                "Col {col}"
                            }
                        }
                        for row in 1..=ROWS {
                            for col in 1..=COLS {
                                div { class: "rounded bg-surface px-2 py-1.5 font-mono text-[11px] text-foreground-muted border border-border",
                                    "R{row:02}·C{col}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
