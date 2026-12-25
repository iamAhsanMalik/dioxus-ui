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
    let stage = match pct {
        0..=24 => "Resolving workspace crates...",
        25..=59 => "Compiling WASM target...",
        60..=89 => "Optimizing bundle assets...",
        _ => "Finalizing deployment...",
    };

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
            div { class: "flex items-baseline justify-between gap-3",
                span { class: "truncate text-xs text-foreground-muted", "{stage}" }
                span { class: "shrink-0 font-mono text-sm font-semibold tabular-nums text-foreground",
                    "{pct}%"
                }
            }
            Progress { aria_label: "Progressbar Demo", value: pct as f64 }
            div { class: "flex items-center justify-between pt-1",
                span { class: "text-xs text-foreground-subtle",
                    if paused() {
                        "Paused"
                    } else {
                        "Updating every second"
                    }
                }
                div { class: "flex items-center gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| paused.toggle(),
                        if paused() {
                            "Resume"
                        } else {
                            "Pause"
                        }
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
