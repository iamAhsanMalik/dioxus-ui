use dioxus::prelude::*;
use dioxus_components::progress::*;
use std::time::Duration;

#[component]
pub fn Demo() -> Element {
    let mut progress = use_signal(|| 36usize);
    let mut paused = use_signal(|| false);

    use_future(move || async move {
        loop {
            dioxus_timers::sleep(Duration::from_secs(1)).await;
            if !paused() {
                let mut current = progress.write();
                *current = (*current + fastrand::usize(6..22)) % 101;
            }
        }
    });

    let pct = progress();
    let stage = match pct {
        0..=24 => "Resolving workspace crates...",
        25..=59 => "Compiling WASM target...",
        60..=89 => "Optimizing bundle assets...",
        _ => "Finalizing deployment...",
    };

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-3 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Release Pipeline" }
                    p { class: "mt-0.5 text-xs text-foreground-muted", "{stage}" }
                }
                span { class: "font-mono text-sm font-semibold text-foreground", "{pct}%" }
            }
            Progress { aria_label: "Progressbar Demo", value: pct as f64 }
            div { class: "mt-4 flex items-center justify-between border-t border-border pt-3",
                span { class: "text-xs text-foreground-subtle",
                    if paused() {
                        "Paused"
                    } else {
                        "Auto-updating every second"
                    }
                }
                div { class: "flex items-center gap-2",
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground transition-colors hover:bg-surface-hover",
                        onclick: move |_| paused.toggle(),
                        if paused() {
                            "Resume"
                        } else {
                            "Pause"
                        }
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground transition-colors hover:bg-surface-hover",
                        onclick: move |_| progress.set(0),
                        "Reset"
                    }
                }
            }
        }
    }
}
