use dioxus::prelude::*;
use dioxus_icons::lucide::{Volume2, VolumeX};
use dioxus_primitives::{
    dioxus_attributes::attributes,
    merge_attributes,
    Sound::{
        self, ProviderProps as SoundProviderProps, RegionProps as SoundRegionProps, SoundEvent,
        SoundProfile,
    },
};

pub use dioxus_primitives::Sound::{
    play_sound, try_use_sound, use_sound, SoundContext, SoundTuner, SoundWaveform,
};

#[css_module("/src/components/sound/style.css")]
pub struct Styles;

/// Size preset for [`SoundToggle`] and [`SoundProfilePicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SoundControlSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl SoundControlSize {
    fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Styled alias for [`dioxus_primitives::Sound::Provider`].
#[component]
pub fn SoundProvider(props: SoundProviderProps) -> Element {
    rsx! {
        Sound::Provider {
            enabled: props.enabled,
            default_enabled: props.default_enabled,
            on_enabled_change: props.on_enabled_change,
            profile: props.profile,
            default_profile: props.default_profile,
            on_profile_change: props.on_profile_change,
            volume: props.volume,
            default_volume: props.default_volume,
            on_volume_change: props.on_volume_change,
            respect_reduced_motion: props.respect_reduced_motion,
            haptic_fallback: props.haptic_fallback,
            persist_key: props.persist_key,
            {props.children}
        }
    }
}

/// Styled alias for [`dioxus_primitives::Sound::Region`].
#[component]
pub fn SoundRegion(props: SoundRegionProps) -> Element {
    rsx! {
        Sound::Region {
            disabled: props.disabled,
            profile: props.profile,
            volume: props.volume,
            {props.children}
        }
    }
}

/// Styled mute/unmute tactile sound toggle button with Lucide `Volume2` / `VolumeX` icons.
#[component]
pub fn SoundToggle(
    #[props(default)] size: SoundControlSize,
    #[props(default = true)] show_label: bool,
    #[props(default = "Sound On".to_string())] on_label: String,
    #[props(default = "Muted".to_string())] off_label: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let sound = use_sound();
    let is_on = (sound.enabled)();
    let base = attributes!(button {
        class: Styles::dx_sound_toggle,
        "data-slot": "sound-toggle",
        "data-size": size.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        Sound::Toggle {
            attributes: merged,
            if is_on {
                Volume2 { size: 15 }
                if show_label {
                    span { "{on_label}" }
                }
            } else {
                VolumeX { size: 15 }
                if show_label {
                    span { "{off_label}" }
                }
            }
        }
    }
}

/// Styled segmented profile picker (`Muted` | `Mechanical` | `Soft` | `Crisp`).
#[component]
pub fn SoundProfilePicker(
    #[props(default)] size: SoundControlSize,
    #[props(default = true)] show_muted_option: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let sound = use_sound();
    let is_on = (sound.enabled)();
    let active_profile = (sound.profile)();

    let base = attributes!(div {
        class: Styles::dx_sound_picker,
        role: "group",
        aria_label: "Tactile sound profile",
        "data-slot": "sound-profile-picker",
        "data-size": size.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    let select_profile = move |profile: SoundProfile| {
        sound.set_profile.call(profile);
        if !(sound.enabled)() {
            sound.set_enabled.call(true);
        }
        sound.play_custom(SoundEvent::ToggleOn, profile.tuner());
    };

    rsx! {
        div { ..merged,
            if show_muted_option {
                button {
                    r#type: "button",
                    class: Styles::dx_sound_picker_btn,
                    "data-active": if !is_on { "true" } else { "false" },
                    aria_pressed: if !is_on { "true" } else { "false" },
                    onclick: move |_| {
                        sound.set_enabled.call(false);
                    },
                    VolumeX { size: 13 }
                    span { "Muted" }
                }
            }
            button {
                r#type: "button",
                class: Styles::dx_sound_picker_btn,
                "data-active": if is_on && active_profile == SoundProfile::Mechanical { "true" } else { "false" },
                aria_pressed: if is_on && active_profile == SoundProfile::Mechanical { "true" } else { "false" },
                onclick: move |_| select_profile(SoundProfile::Mechanical),
                Volume2 { size: 13 }
                span { "Mechanical" }
            }
            button {
                r#type: "button",
                class: Styles::dx_sound_picker_btn,
                "data-active": if is_on && active_profile == SoundProfile::Soft { "true" } else { "false" },
                aria_pressed: if is_on && active_profile == SoundProfile::Soft { "true" } else { "false" },
                onclick: move |_| select_profile(SoundProfile::Soft),
                span { "Soft" }
            }
            button {
                r#type: "button",
                class: Styles::dx_sound_picker_btn,
                "data-active": if is_on && active_profile == SoundProfile::Crisp { "true" } else { "false" },
                aria_pressed: if is_on && active_profile == SoundProfile::Crisp { "true" } else { "false" },
                onclick: move |_| select_profile(SoundProfile::Crisp),
                span { "Crisp" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::button::Button;
    use crate::components::switch::Switch;

    #[test]
    fn batch11_sound_provider_toggle_picker_and_wired_components_render_via_ssr() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                SoundProvider {
                    default_enabled: true,
                    default_profile: SoundProfile::Mechanical,
                    SoundToggle {}
                    SoundProfilePicker {}
                    Button { sound: Some(SoundEvent::Success), "Save" }
                    Switch { default_checked: true }
                    SoundRegion { disabled: true,
                        Button { sound_disabled: true, "Silent Action" }
                    }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-slot="sound-toggle""#));
        assert!(html.contains(r#"data-slot="sound-profile-picker""#));
        assert!(html.contains("Sound On"));
        assert!(html.contains("Mechanical"));
        assert!(html.contains("Soft"));
        assert!(html.contains("Crisp"));
        assert!(html.contains("Save"));
    }
}
