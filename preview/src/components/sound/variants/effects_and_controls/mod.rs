use dioxus::prelude::*;
use dioxus_components::sound::{
    use_sound, SoundControlSize, SoundEvent, SoundProfile, SoundProfilePicker, SoundProvider,
    SoundRegion, SoundToggle,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        SoundProvider {
            default_enabled: true,
            default_profile: SoundProfile::Mechanical,
            default_volume: 0.75,
            SoundControlsPanel {}
        }
    }
}

#[component]
fn SoundControlsPanel() -> Element {
    let sound = use_sound();
    let mut last_event = use_signal(|| "None".to_string());
    let enabled = (sound.enabled)();
    let profile = (sound.profile)();
    let volume = (sound.volume)();
    let volume_pct = (volume * 100.0).round() as i32;

    let effects = [
        ("Tick", SoundEvent::Tick),
        ("Toggle On", SoundEvent::ToggleOn),
        ("Toggle Off", SoundEvent::ToggleOff),
        ("Pop", SoundEvent::Pop),
        ("Detent", SoundEvent::Detent),
        ("Success", SoundEvent::Success),
        ("Error", SoundEvent::Error),
        ("Silent", SoundEvent::Silent),
    ];

    rsx! {
        div {
            id: "w3-sound-container",
            class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",

            div { class: "flex flex-wrap items-center justify-between gap-3",
                div { class: "flex flex-col gap-0.5",
                    span { class: "text-sm font-semibold text-foreground", "Effects & Audio Controls" }
                    span { class: "text-xs text-foreground-subtle",
                        "Control mute state, profile preset, and master volume via use_sound()."
                    }
                }
                SoundToggle {
                    id: "w3-sound-toggle",
                    size: SoundControlSize::Sm,
                }
            }

            div { class: "flex flex-col gap-2",
                span { class: "text-xs font-medium text-foreground-muted", "Profile" }
                SoundProfilePicker {
                    id: "w3-sound-profile-picker",
                    size: SoundControlSize::Sm,
                }
            }

            div { class: "flex flex-col gap-1.5",
                div { class: "flex items-center justify-between gap-2",
                    label {
                        r#for: "w3-sound-volume-slider",
                        class: "text-xs font-medium text-foreground-muted",
                        "Master volume"
                    }
                    span {
                        id: "w3-sound-volume-readout",
                        class: "text-xs font-medium tabular-nums text-foreground",
                        "{volume_pct}%"
                    }
                }
                input {
                    id: "w3-sound-volume-slider",
                    r#type: "range",
                    min: "0",
                    max: "100",
                    step: "5",
                    value: "{volume_pct}",
                    class: "w-full",
                    oninput: move |evt| {
                        if let Ok(pct) = evt.value().parse::<f32>() {
                            sound.set_volume.call((pct / 100.0).clamp(0.0, 1.0));
                        }
                    },
                }
            }

            div { class: "flex flex-col gap-2",
                span { class: "text-xs font-medium text-foreground-muted", "Sound events" }
                div { class: "flex flex-wrap gap-2",
                    for (label, event) in effects {
                        button {
                            r#type: "button",
                            class: "rounded-md border border-border bg-surface px-3 py-1.5 text-xs font-medium text-foreground hover:bg-surface-hover",
                            onclick: move |_| {
                                sound.play(event);
                                last_event.set(event.as_str().to_string());
                            },
                            "{label}"
                        }
                    }
                }
            }

            SoundRegion { disabled: true,
                div { class: "flex items-center justify-between gap-2 rounded-lg border border-border bg-surface px-3 py-2",
                    span { class: "text-xs text-foreground-muted", "Scoped muted region" }
                    MutedRegionTrigger {
                        on_trigger: move |_| last_event.set("suppressed (muted region)".to_string()),
                    }
                }
            }

            p {
                id: "w3-sound-status",
                role: "status",
                class: "m-0 text-xs text-foreground-subtle",
                "Enabled: {enabled} | Profile: {profile.as_str()} | Volume: {volume_pct}% | Last cue: {last_event()}"
            }
        }
    }
}

#[component]
fn MutedRegionTrigger(on_trigger: Callback<()>) -> Element {
    let scoped = use_sound();
    rsx! {
        button {
            id: "w3-sound-muted-region-btn",
            r#type: "button",
            class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
            onclick: move |_| {
                scoped.play(SoundEvent::Success);
                on_trigger.call(());
            },
            "Test Silent Action"
        }
    }
}
