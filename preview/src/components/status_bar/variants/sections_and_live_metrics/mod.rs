use dioxus::prelude::*;
use dioxus_components::status_bar::StatusSectionAlign;
use dioxus_components::StatusBar;

const BRANCHES: [&str; 3] = ["main", "feat/wave-3-tier2", "release/0.8"];
const ENCODINGS: [&str; 3] = ["UTF-8", "ASCII", "UTF-16"];

#[component]
pub fn Demo() -> Element {
    let mut branch_idx = use_signal(|| 0usize);
    let mut encoding_idx = use_signal(|| 0usize);
    let mut errors = use_signal(|| 0usize);
    let mut warnings = use_signal(|| 2usize);
    let mut line = use_signal(|| 42usize);
    let mut col = use_signal(|| 8usize);
    let mut last_event = use_signal(|| String::from("Idle"));

    let branch = BRANCHES[branch_idx()];
    let encoding = ENCODINGS[encoding_idx()];
    let diagnostics_label = format!("{}E / {}W", errors(), warnings());

    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Sections & Live Metrics" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Start, center, and end regions with interactive StatusBar::Item triggers."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "StatusBar"
                }
            }

            div { class: "mb-3 flex flex-wrap items-center gap-2",
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| {
                        line.with_mut(|l| *l += 1);
                        col.with_mut(|c| *c = (*c + 4) % 80 + 1);
                        last_event.set("Cursor moved".into());
                    },
                    "Advance cursor"
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| {
                        errors.with_mut(|e| *e += 1);
                        last_event.set("Simulated build error".into());
                    },
                    "Add error"
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| {
                        errors.set(0);
                        warnings.set(0);
                        last_event.set("Diagnostics cleared".into());
                    },
                    "Clear diagnostics"
                }
            }

            div { class: "overflow-hidden rounded-lg border border-border bg-surface-subtle",
                div { class: "border-b border-border px-4 py-3 font-mono text-xs text-foreground-muted",
                    "pub fn launch_workspace() -> Element {{ rsx! {{ App {{}} }} }}"
                }
                StatusBar::Root {
                    id: "w3-status-bar-root",
                    aria_label: "Workspace live metrics status bar".to_string(),
                    StatusBar::Section { align: StatusSectionAlign::Start,
                        StatusBar::Item {
                            onclick: move |_| {
                                let next = (branch_idx() + 1) % BRANCHES.len();
                                branch_idx.set(next);
                                last_event.set(format!("Branch: {}", BRANCHES[next]));
                            },
                            "Branch: {branch}"
                        }
                        StatusBar::Separator {}
                        StatusBar::Item {
                            onclick: move |_| {
                                if errors() > 0 {
                                    errors.set(0);
                                    last_event.set("Errors cleared from status bar".into());
                                } else {
                                    warnings.with_mut(|w| *w = (*w + 1) % 5);
                                    last_event.set("Warnings updated".into());
                                }
                            },
                            "{diagnostics_label}"
                        }
                    }
                    StatusBar::Separator {}
                    StatusBar::Section { align: StatusSectionAlign::Center,
                        StatusBar::Item {
                            if errors() == 0 {
                                "Build: Passing"
                            } else {
                                "Build: Attention"
                            }
                        }
                    }
                    StatusBar::Separator {}
                    StatusBar::Section { align: StatusSectionAlign::End,
                        StatusBar::Item { "Ln {line()}, Col {col()}" }
                        StatusBar::Separator {}
                        StatusBar::Item {
                            onclick: move |_| {
                                let next = (encoding_idx() + 1) % ENCODINGS.len();
                                encoding_idx.set(next);
                                last_event.set(format!("Encoding: {}", ENCODINGS[next]));
                            },
                            "{encoding}"
                        }
                    }
                }
            }

            div { class: "mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-border pt-2.5 text-xs",
                p {
                    id: "w3-status-bar-event",
                    class: "font-mono text-foreground-muted",
                    "Last action: {last_event()}"
                }
                span { class: "text-[11px] text-foreground-subtle",
                    "Click Branch, diagnostics, or encoding"
                }
            }
        }
    }
}
