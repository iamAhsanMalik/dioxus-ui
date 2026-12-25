use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::toast::{
    use_toast, ToastOptions, ToastPosition, ToastProgressKind, ToastProvider, ToastType,
    ToastUpdate, ToastVariant,
};
use std::time::Duration;

#[component]
pub fn Demo() -> Element {
    let mut position = use_signal(|| ToastPosition::BottomRight);

    rsx! {
        ToastProvider {
            position: position(),
            ToastStudio {
                position: position(),
                on_position_change: move |next| position.set(next),
            }
        }
    }
}

#[component]
fn ToastStudio(position: ToastPosition, on_position_change: Callback<ToastPosition>) -> Element {
    let toast_api = use_toast();
    let mut variant = use_signal(|| ToastVariant::Soft);
    let mut progress_kind = use_signal(|| ToastProgressKind::Countdown);
    let mut uploading = use_signal(|| false);
    let mut last_event = use_signal(|| {
        "Pick a position, surface style, and progress mode, then trigger a toast.".to_string()
    });

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.3rem 0.65rem; border-radius: 9999px; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer; white-space: nowrap;"
        } else {
            "padding: 0.3rem 0.65rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer; white-space: nowrap;"
        }
    };

    let positions = [
        ("Top Left", ToastPosition::TopLeft),
        ("Top Center", ToastPosition::TopCenter),
        ("Top Right", ToastPosition::TopRight),
        ("Bottom Left", ToastPosition::BottomLeft),
        ("Bottom Center", ToastPosition::BottomCenter),
        ("Bottom Right", ToastPosition::BottomRight),
    ];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 42rem; display: flex; flex-direction: column; gap: 1.1rem;",

            // Header
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.15rem;",
                    span { class: "text-sm font-semibold text-foreground", "Toast Notification Studio" }
                    span { class: "text-xs text-foreground-subtle",
                        "Test viewport positions, surface variants, progress indicators, actions, and live job updates."
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        toast_api.dismiss_all();
                        last_event.set("Dismissed all active toasts.".to_string());
                    },
                    "Clear All"
                }
            }

            // Surface Variant & Progress Mode Controls
            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr)); gap: 0.9rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                    span { class: "text-xs font-semibold text-foreground", "Surface Variant" }
                    div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                        for (label_text, target) in [
                            ("Soft", ToastVariant::Soft),
                            ("Solid", ToastVariant::Solid),
                            ("Outline", ToastVariant::Outline),
                        ] {
                            button {
                                r#type: "button",
                                style: pill_style(variant() == target),
                                aria_pressed: if variant() == target { "true" } else { "false" },
                                onclick: move |_| variant.set(target),
                                "{label_text}"
                            }
                        }
                    }
                }
                div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                    span { class: "text-xs font-semibold text-foreground", "Progress Style" }
                    div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                        for (label_text, target) in [
                            ("Countdown", ToastProgressKind::Countdown),
                            ("Linear", ToastProgressKind::Linear),
                            ("Circular", ToastProgressKind::Circular),
                            ("Indeterminate", ToastProgressKind::Indeterminate),
                        ] {
                            button {
                                r#type: "button",
                                style: pill_style(progress_kind() == target),
                                aria_pressed: if progress_kind() == target { "true" } else { "false" },
                                onclick: move |_| progress_kind.set(target),
                                "{label_text}"
                            }
                        }
                    }
                }
            }

            // 6-Position Viewport Grid
            div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                span { class: "text-xs font-semibold text-foreground", "Viewport Position" }
                div { style: "display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 0.4rem;",
                    for (label_text, target) in positions {
                        button {
                            r#type: "button",
                            style: if position == target {
                                "padding: 0.4rem 0.5rem; border-radius: 0.5rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;"
                            } else {
                                "padding: 0.4rem 0.5rem; border-radius: 0.5rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer;"
                            },
                            aria_pressed: if position == target { "true" } else { "false" },
                            onclick: move |_| {
                                on_position_change.call(target);
                                last_event.set(format!("Toast anchor moved to {label_text}."));
                            },
                            "{label_text}"
                        }
                    }
                }
            }

            // Action Triggers (preserves "Info (60s)" Playwright anchor)
            div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; padding-top: 0.65rem; border-top: 1px solid var(--border, #334155);",
                Button {
                    r#type: "button",
                    "data-style": "outline",
                    onclick: move |_| {
                        toast_api.show(
                            "Custom Toast".to_string(),
                            ToastType::Info,
                            ToastOptions::new()
                                .description("Some info you need")
                                .variant(variant())
                                .progress_kind(progress_kind())
                                .duration(Duration::from_secs(60))
                                .permanent(false),
                        );
                        last_event.set("Triggered Info (60s) toast.".to_string());
                    },
                    "Info (60s)"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| {
                        toast_api.show(
                            "Deployment live".to_string(),
                            ToastType::Success,
                            ToastOptions::new()
                                .description("Production build v0.8.2 is serving traffic.")
                                .variant(variant())
                                .progress_kind(progress_kind())
                                .duration(Duration::from_secs(6))
                                .action(
                                    "Undo",
                                    Callback::new(move |_| {
                                        last_event.set("Undo action clicked on Success toast.".to_string());
                                    }),
                                ),
                        );
                        last_event.set("Triggered Success toast with Undo action.".to_string());
                    },
                    "Success + Undo"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        toast_api.show(
                            "Rate limit approaching".to_string(),
                            ToastType::Warning,
                            ToastOptions::new()
                                .description("85% of your hourly API quota has been used.")
                                .variant(variant())
                                .progress_kind(progress_kind())
                                .duration(Duration::from_secs(8)),
                        );
                        last_event.set("Triggered Warning toast.".to_string());
                    },
                    "Warning"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    onclick: move |_| {
                        toast_api.show(
                            "Build failed".to_string(),
                            ToastType::Error,
                            ToastOptions::new()
                                .description("Check the compiler diagnostics in the logs tab.")
                                .variant(variant())
                                .permanent(true)
                                .action(
                                    "Retry",
                                    Callback::new(move |_| {
                                        last_event.set("Retry clicked on Error toast.".to_string());
                                    }),
                                ),
                        );
                        last_event.set("Triggered permanent Error toast with Retry.".to_string());
                    },
                    "Error + Retry"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Primary,
                    disabled: uploading(),
                    onclick: move |_| {
                        uploading.set(true);
                        let chosen_variant = variant();
                        let chosen_kind = match progress_kind() {
                            ToastProgressKind::Circular => ToastProgressKind::Circular,
                            ToastProgressKind::Indeterminate => ToastProgressKind::Indeterminate,
                            _ => ToastProgressKind::Linear,
                        };
                        let id = toast_api.show(
                            "Deploying release...".to_string(),
                            ToastType::Loading,
                            ToastOptions::new()
                                .description("Uploading WASM bundle (15%)")
                                .variant(chosen_variant)
                                .progress(15.0)
                                .progress_kind(chosen_kind)
                                .show_progress_label(true),
                        );
                        last_event.set("Started live 0% → 100% upload simulation.".to_string());
                        spawn(async move {
                            for (pct, msg) in [
                                (45.0, "Optimizing assets (45%)"),
                                (78.0, "Warming edge cache (78%)"),
                            ] {
                                dioxus_timers::sleep(Duration::from_millis(650)).await;
                                toast_api.update(
                                    id,
                                    ToastUpdate::new()
                                        .description(Some(msg))
                                        .progress(Some(pct)),
                                );
                            }
                            dioxus_timers::sleep(Duration::from_millis(650)).await;
                            toast_api.update(
                                id,
                                ToastUpdate::new()
                                    .title("Release deployed")
                                    .description(Some("Live across 38 edge regions."))
                                    .toast_type(ToastType::Success)
                                    .progress(Some(100.0))
                                    .spinner(false)
                                    .permanent(false)
                                    .duration(Some(Duration::from_secs(4))),
                            );
                            uploading.set(false);
                            last_event.set("Upload toast updated in-place to Success (100%).".to_string());
                        });
                    },
                    if uploading() { "Uploading..." } else { "Live Upload (0→100%)" }
                }
            }

            // Fixed-height status line (zero CLS)
            p {
                class: "m-0 font-mono text-xs text-foreground-muted",
                role: "status",
                style: "min-height: 1.25rem; line-height: 1.25rem;",
                "{last_event}"
            }
        }
    }
}
