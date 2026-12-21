use dioxus::prelude::*;
use dioxus_components::Sound;
use dioxus_primitives::Sound::{play_sound, SoundEvent, SoundProfile};

#[component]
pub fn Demo() -> Element {
    rsx! {
        Sound::Provider {
            default_enabled: true,
            default_profile: SoundProfile::Mechanical,
            div { class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
                div { class: "flex items-center justify-between gap-3",
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-sm font-semibold text-foreground", "Tactile Audio Feedback" }
                        span { class: "text-xs text-foreground-subtle",
                            "Zero-asset Web Audio synthesis. Switch profiles or trigger individual cues."
                        }
                    }
                    Sound::Toggle {}
                }
                Sound::ProfilePicker {}
                Sound::Region {
                    div { class: "flex flex-wrap gap-2",
                        for (label, event) in [
                            ("Tick", SoundEvent::Tick),
                            ("Pop", SoundEvent::Pop),
                            ("Toggle On", SoundEvent::ToggleOn),
                            ("Success", SoundEvent::Success),
                            ("Error", SoundEvent::Error),
                        ] {
                            button {
                                r#type: "button",
                                class: "rounded-md border border-border bg-surface px-3 py-1.5 text-xs font-medium text-foreground hover:bg-surface-hover",
                                onclick: move |_| play_sound(event),
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    }
}
