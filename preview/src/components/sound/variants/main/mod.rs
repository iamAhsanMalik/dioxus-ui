use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::Sound;
use dioxus_primitives::Sound::{play_sound, SoundEvent, SoundProfile};

#[component]
pub fn Demo() -> Element {
    let mut last_cue = use_signal(|| "Ready");

    rsx! {
        Sound::Provider {
            default_enabled: true,
            default_profile: SoundProfile::Mechanical,
            div {
                class: "w-full rounded-xl border border-border bg-surface p-4",
                style: "max-width: 30rem; display: flex; flex-direction: column; gap: 0.875rem;",
                div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                    div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                        span { class: "text-sm font-semibold text-foreground",
                            "Tactile Audio Feedback"
                        }
                        span { class: "text-xs text-foreground-muted",
                            "Synthesized Web Audio cues with profile presets"
                        }
                    }
                    Sound::Toggle {}
                }
                Sound::ProfilePicker {}
                Sound::Region {
                    div {
                        class: "rounded-lg border border-border bg-surface-subtle p-3",
                        style: "display: flex; flex-wrap: wrap; gap: 0.5rem;",
                        for (label , event) in [
                            ("Tick", SoundEvent::Tick),
                            ("Pop", SoundEvent::Pop),
                            ("Toggle On", SoundEvent::ToggleOn),
                            ("Success", SoundEvent::Success),
                            ("Error", SoundEvent::Error),
                        ] {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    play_sound(event);
                                    last_cue.set(label);
                                },
                                "{label}"
                            }
                        }
                    }
                }
                div {
                    class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                    style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                    span { class: "text-xs text-foreground-muted", "Last cue triggered" }
                    span { class: "font-mono text-xs font-medium text-foreground", "{last_cue()}" }
                }
            }
        }
    }
}
