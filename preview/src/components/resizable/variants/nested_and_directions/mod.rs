use dioxus::prelude::*;
use dioxus_components::Resizable;
use dioxus_components::resizable::ResizableOrientation;

#[component]
pub fn Demo() -> Element {
    let mut h_sizes = use_signal(|| vec![30.0f64, 70.0f64]);
    let mut v_sizes = use_signal(|| vec![65.0f64, 35.0f64]);
    let mut lock_vertical = use_signal(|| false);
    let mut step = use_signal(|| 5.0f64);

    let left_pct = h_sizes().first().copied().unwrap_or(30.0).round() as i32;
    let right_pct = h_sizes().get(1).copied().unwrap_or(70.0).round() as i32;
    let top_pct = v_sizes().first().copied().unwrap_or(65.0).round() as i32;
    let bottom_pct = v_sizes().get(1).copied().unwrap_or(35.0).round() as i32;

    rsx! {
        div {
            id: "w3-resizable-root",
            class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "Nested Split Directions"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Horizontal outer group enclosing a vertical inner split with live size tracking."
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    div { class: "flex items-center gap-1 rounded-md border border-border bg-surface-subtle p-0.5",
                        for s in [2.0f64, 5.0f64, 10.0f64] {
                            button {
                                r#type: "button",
                                class: if (step() - s).abs() < 0.1 { "rounded bg-surface px-2 py-0.5 font-mono text-[11px] font-medium text-foreground shadow-xs" } else { "rounded px-2 py-0.5 font-mono text-[11px] text-foreground-muted hover:text-foreground" },
                                onclick: move |_| step.set(s),
                                "{s as u32}%"
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        class: if lock_vertical() { "rounded-md border border-border-strong bg-surface-elevated px-2.5 py-1 text-xs font-medium text-foreground" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                        aria_pressed: lock_vertical().to_string(),
                        onclick: move |_| lock_vertical.toggle(),
                        if lock_vertical() { "Unlock Console" } else { "Lock Console" }
                    }
                }
            }

            div {
                id: "w3-resizable-board",
                class: "h-64 w-full overflow-hidden rounded-lg border border-border bg-surface-subtle",
                Resizable::Group {
                    orientation: ResizableOrientation::Horizontal,
                    default_sizes: vec![30.0, 70.0],
                    on_layout_change: move |next: Vec<f64>| h_sizes.set(next),
                    Resizable::Panel { index: 0, default_size: 30.0, min_size: 18.0, max_size: 50.0,
                        div { class: "flex h-full flex-col justify-between p-3",
                            div {
                                span { class: "text-xs font-semibold text-foreground", "Sidebar" }
                                p { class: "mt-1 text-xs text-foreground-muted",
                                    "Workspace tree and outline."
                                }
                            }
                            span { class: "font-mono text-[11px] text-foreground-subtle",
                                "{left_pct}%"
                            }
                        }
                    }
                    Resizable::Handle { index: 0, step: step() }
                    Resizable::Panel { index: 1, default_size: 70.0, min_size: 50.0, max_size: 82.0,
                        Resizable::Group {
                            orientation: ResizableOrientation::Vertical,
                            default_sizes: vec![65.0, 35.0],
                            on_layout_change: move |next: Vec<f64>| v_sizes.set(next),
                            Resizable::Panel { index: 0, default_size: 65.0, min_size: 35.0, max_size: 80.0,
                                div { class: "flex h-full flex-col justify-between p-3",
                                    div {
                                        span { class: "text-xs font-semibold text-foreground", "Editor" }
                                        p { class: "mt-1 font-mono text-xs text-foreground-muted",
                                            "fn main() {{ launch(app); }}"
                                        }
                                    }
                                    span { class: "font-mono text-[11px] text-foreground-subtle",
                                        "{top_pct}% height"
                                    }
                                }
                            }
                            Resizable::Handle {
                                index: 0,
                                step: step(),
                                disabled: lock_vertical(),
                            }
                            Resizable::Panel { index: 1, default_size: 35.0, min_size: 20.0, max_size: 65.0,
                                div { class: "flex h-full flex-col justify-between bg-surface p-3",
                                    div {
                                        span { class: "text-xs font-semibold text-foreground",
                                            if lock_vertical() { "Console (Locked)" } else { "Console" }
                                        }
                                        p { class: "mt-1 font-mono text-[11px] text-foreground-muted",
                                            "Build ready · 0 warnings"
                                        }
                                    }
                                    span { class: "font-mono text-[11px] text-foreground-subtle",
                                        "{bottom_pct}% height"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "mt-3 flex flex-wrap items-center justify-between gap-2 text-[11px] text-foreground-subtle",
                span { class: "font-mono", "H: {left_pct}% / {right_pct}% · V: {top_pct}% / {bottom_pct}%" }
                span { "Keyboard step: {step() as u32}% (arrow keys on handle)" }
            }
        }
    }
}
