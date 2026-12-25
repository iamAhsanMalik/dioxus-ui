use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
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
    let (stage, step_idx) = match pct {
        0..=24 => ("Resolving workspace crates...", 0usize),
        25..=59 => ("Compiling WASM target...", 1usize),
        60..=89 => ("Optimizing bundle assets...", 2usize),
        _ => ("Finalizing deployment...", 3usize),
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: baseline; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem; min-width: 0;",
                    span { class: "text-sm font-semibold text-foreground", "WASM Build Pipeline" }
                    span { class: "truncate text-xs text-foreground-muted", "{stage}" }
                }
                span { class: "shrink-0 font-mono text-sm font-semibold tabular-nums text-foreground",
                    "{pct}%"
                }
            }

            // Preserves exact Playwright anchor: progressbar named "Progressbar Demo"
            Progress { aria_label: "Progressbar Demo", value: pct as f64 }

            // 4-Stage Pipeline Pills
            div { style: "display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 0.35rem;",
                for (idx, label) in ["Resolve", "Compile", "Optimize", "Deploy"].iter().enumerate() {
                    span {
                        key: "{label}",
                        class: "rounded-md border px-2 py-1 text-center font-mono text-xs",
                        style: if idx <= step_idx {
                            "border-color: #4f46e5; background: rgba(79,70,229,0.14); color: inherit; font-weight: 600;"
                        } else {
                            "border-color: var(--border, #334155); opacity: 0.55;"
                        },
                        "{label}"
                    }
                }
            }

            div {
                class: "border-t border-border pt-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-xs text-foreground-subtle",
                    if paused() {
                        "Paused"
                    } else {
                        "Updating every second"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.45rem;",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| paused.toggle(),
                        if paused() { "Resume" } else { "Pause" }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| progress.set(0),
                        "Reset"
                    }
                }
            }
        }
    }
}
