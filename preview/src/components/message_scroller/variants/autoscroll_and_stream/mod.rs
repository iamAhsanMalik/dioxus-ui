use dioxus::prelude::*;
use dioxus_components::message_scroller::{is_at_bottom, DEFAULT_FOLLOW_THRESHOLD_PX};
use dioxus_components::MessageScroller;

const STREAM_CHUNKS: [&str; 4] = [
    "Token burst 1: Initializing viewport...",
    "Token burst 2: Checking scroll threshold...",
    "Token burst 3: Appending streamed delta...",
    "Token burst 4: Response finalized.",
];

#[component]
pub fn Demo() -> Element {
    let mut messages = use_signal(|| {
        (1..=10)
            .map(|i| format!("Log #{i}: Initial conversation message"))
            .collect::<Vec<_>>()
    });
    let mut auto_follow = use_signal(|| true);
    let mut pinned = use_signal(|| true);
    let mut unread = use_signal(|| 0usize);
    let mut stream_tick = use_signal(|| 0usize);
    let mut last_event = use_signal(|| String::from("Pinned to tail"));

    let threshold_check = is_at_bottom(260.0, 200.0, 480.0, DEFAULT_FOLLOW_THRESHOLD_PX);

    rsx! {
        div { class: "w-full max-w-xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-3 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Autoscroll & Stream" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Exercises auto_follow, stream_tick, follow_threshold, and JumpToBottom callbacks."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] font-medium text-foreground-muted",
                    "{messages().len()} msgs"
                }
            }

            div { class: "mb-3 flex flex-wrap items-center gap-2",
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| {
                        let next = !auto_follow();
                        auto_follow.set(next);
                        last_event.set(if next {
                            "Auto-follow enabled".into()
                        } else {
                            "Auto-follow paused".into()
                        });
                    },
                    if auto_follow() {
                        "Auto-follow: On"
                    } else {
                        "Auto-follow: Off"
                    }
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| {
                        let chunk = STREAM_CHUNKS[stream_tick() % STREAM_CHUNKS.len()];
                        stream_tick.with_mut(|t| *t += 1);
                        let idx = messages().len() + 1;
                        messages.with_mut(|list| list.push(format!("Log #{idx}: {chunk}")));
                        if !auto_follow() || !pinned() {
                            unread.with_mut(|u| *u += 1);
                        }
                        last_event.set(format!("Stream tick #{}", stream_tick()));
                    },
                    "Stream token"
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| {
                        unread.with_mut(|u| *u += 2);
                        pinned.set(false);
                        last_event.set("Simulated scrolled-up unread items".into());
                    },
                    "Queue 2 unread"
                }
            }

            MessageScroller::Root {
                id: "w3-message-scroller-root",
                auto_follow: auto_follow(),
                item_count: messages().len(),
                stream_tick: stream_tick(),
                unread_count: unread(),
                follow_threshold: DEFAULT_FOLLOW_THRESHOLD_PX,
                on_pinned_change: move |is_pinned: bool| {
                    pinned.set(is_pinned);
                    last_event.set(if is_pinned {
                        "Pinned to tail".into()
                    } else {
                        "Detached from tail".into()
                    });
                },
                on_jump_to_bottom: move |_| {
                    unread.set(0);
                    pinned.set(true);
                    last_event.set("Jumped to latest message".into());
                },
                MessageScroller::Viewport {
                    aria_label: "Streaming conversation log".to_string(),
                    style: "max-height: 220px; overflow-y: auto;",
                    MessageScroller::List {
                        for (idx, msg) in messages().into_iter().enumerate() {
                            div {
                                key: "w3-msg-{idx}",
                                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2 text-xs text-foreground",
                                "{msg}"
                            }
                        }
                    }
                }
                MessageScroller::JumpToBottom { always_visible: true }
            }

            div { class: "mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-border pt-2.5 text-xs",
                p {
                    id: "w3-message-scroller-status",
                    class: "font-mono text-foreground-muted",
                    "Status: {last_event()} | Tick: {stream_tick()}"
                }
                span { class: "font-mono text-[11px] text-foreground-subtle",
                    "Threshold {DEFAULT_FOLLOW_THRESHOLD_PX}px | Sample at_bottom={threshold_check}"
                }
            }
        }
    }
}
