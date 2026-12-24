use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::Sound;
use dioxus_primitives::Sound::{play_sound, SoundEvent, SoundProfile};

#[component]
pub fn Demo() -> Element {
    rsx! {
        Sound::Provider {
            default_enabled: true,
            default_profile: SoundProfile::Mechanical,
            div { class: "flex w-full max-w-md flex-col gap-4",
                div { class: "flex items-center justify-between gap-3",
                    span { class: "text-sm font-medium text-foreground", "Tactile Audio Feedback" }
                    Sound::Toggle {}
                }
                Sound::ProfilePicker {}
                Sound::Region {
                    div { class: "flex flex-wrap gap-2",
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
