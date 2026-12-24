use super::{ComponentDemoData, ComponentType, ComponentVariantDemoData, HighlightedCode};

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ComponentCategory {
    Forms,
    Navigation,
    Overlays,
    Feedback,
    Disclosure,
    DataDisplay,
}

impl ComponentCategory {
    pub const ALL: &'static [Self] = &[
        Self::Forms,
        Self::Navigation,
        Self::Overlays,
        Self::Feedback,
        Self::Disclosure,
        Self::DataDisplay,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Forms => "Forms",
            Self::Navigation => "Navigation",
            Self::Overlays => "Overlays",
            Self::Feedback => "Feedback",
            Self::Disclosure => "Disclosure",
            Self::DataDisplay => "Data display",
        }
    }
}

pub fn category_of(name: &str) -> ComponentCategory {
    match name {
        "button" | "input" | "textarea" | "label" | "checkbox" | "switch" | "radio_group"
        | "toggle" | "toggle_group" | "select" | "combobox" | "slider" | "calendar"
        | "date_picker" | "color_picker" | "field" | "fieldset" | "form" | "number_field"
        | "otp_input" | "rating" | "search_field" | "time_field" | "questionnaire" => {
            ComponentCategory::Forms
        }
        "navbar" | "sidebar" | "tabs" | "pagination" | "menubar" | "toolbar" | "dropdown_menu"
        | "breadcrumb" | "command" | "stepper" => ComponentCategory::Navigation,
        "dialog" | "alert_dialog" | "sheet" | "popover" | "tooltip" | "hover_card" | "drawer"
        | "context_menu" => ComponentCategory::Overlays,
        "toast" | "progress" | "skeleton" | "badge" | "alert" | "meter" | "sound" | "spinner" => {
            ComponentCategory::Feedback
        }
        "accordion" | "collapsible" | "tree_view" => ComponentCategory::Disclosure,
        "avatar" | "card" | "separator" | "aspect_ratio" | "item" | "drag_and_drop_list"
        | "virtual_list" | "scroll_area" | "tag_group" | "carousel" | "data_grid"
        | "description_list" | "image" | "kbd" | "resizable" | "status_bar" | "theme"
        | "attachment" | "bubble" | "marker" | "message" | "message_scroller" | "chart"
        | "audio_player" | "diff" | "dock" | "editor" | "grid_layout" | "list" | "markdown"
        | "pdf_viewer" | "qr_code" | "settings" | "text_view" | "video_player" | "world_map" => {
            ComponentCategory::DataDisplay
        }
        _ => ComponentCategory::DataDisplay,
    }
}

macro_rules! examples {
    ($($name:ident $(($kind:ident))? $([$($variant:ident),*])?),* $(,)?) => {
        $(
            pub(crate) mod $name {
                pub(crate) use dioxus_components::$name as component;
                #[allow(unused)]
                pub use component::*;
                pub(crate) mod variants {
                    pub(crate) mod main;
                    $(
                        $(
                            pub(crate) mod $variant;
                        )*
                    )?
                }
            }
        )*
        pub(crate) static DEMOS: &[ComponentDemoData] = &[
            $(
                examples!(@demo $name $( $kind )? $([$($variant),*])?),
            )*
        ];
    };

    (@kind) => { ComponentType::Normal };
    (@kind normal) => { ComponentType::Normal };
    (@kind block) => { ComponentType::Block };

    // Normal components: no variant-level css_highlighted
    (@demo $name:ident $([$($variant:ident),*])?) => {
        ComponentDemoData {
            name: stringify!($name),
            r#type: ComponentType::Normal,
            description: include_str!(concat!(
                env!("OUT_DIR"),
                "/",
                stringify!($name),
                "/description.txt"
            )),
            docs: include_str!(concat!(env!("OUT_DIR"), "/", stringify!($name), "/docs.html")),
            docs_md: include_str!(concat!(env!("OUT_DIR"), "/", stringify!($name), "/docs.md")),
            component: HighlightedCode {
                source: dioxus_code::code!(concat!("/../components/src/components/", stringify!($name), "/component.rs")),
            },
            style: HighlightedCode {
                source: dioxus_code::code!(concat!("/../components/src/components/", stringify!($name), "/style.css")),
            },
            variants: &[
                ComponentVariantDemoData {
                    name: "main",
                    rs_highlighted: HighlightedCode {
                        source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/main/mod.rs")),
                    },
                    css_highlighted: None,
                    component: $name::variants::main::Demo,
                },
                $(
                    $(
                        ComponentVariantDemoData {
                            name: stringify!($variant),
                            rs_highlighted: HighlightedCode {
                                source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/", stringify!($variant), "/mod.rs")),
                            },
                            css_highlighted: None,
                            component: $name::variants::$variant::Demo,
                        },
                    )*
                )?
            ],
        }
    };

    // Block components: rendered in iframe, with shared demo.css
    (@demo $name:ident block $([$($variant:ident),*])?) => {
        ComponentDemoData {
            name: stringify!($name),
            r#type: ComponentType::Block,
            description: include_str!(concat!(
                env!("OUT_DIR"),
                "/",
                stringify!($name),
                "/description.txt"
            )),
            docs: include_str!(concat!(env!("OUT_DIR"), "/", stringify!($name), "/docs.html")),
            docs_md: include_str!(concat!(env!("OUT_DIR"), "/", stringify!($name), "/docs.md")),
            component: HighlightedCode {
                source: dioxus_code::code!(concat!("/../components/src/components/", stringify!($name), "/component.rs")),
            },
            style: HighlightedCode {
                source: dioxus_code::code!(concat!("/../components/src/components/", stringify!($name), "/style.css")),
            },
            variants: &[
                ComponentVariantDemoData {
                    name: "main",
                    rs_highlighted: HighlightedCode {
                        source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/main/mod.rs")),
                    },
                    css_highlighted: Some(HighlightedCode {
                        source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/demo.css")),
                    }),
                    component: $name::variants::main::Demo,
                },
                $(
                    $(
                        ComponentVariantDemoData {
                            name: stringify!($variant),
                            rs_highlighted: HighlightedCode {
                                source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/", stringify!($variant), "/mod.rs")),
                            },
                            css_highlighted: Some(HighlightedCode {
                                source: dioxus_code::code!(concat!("/src/components/", stringify!($name), "/variants/demo.css")),
                            }),
                            component: $name::variants::$variant::Demo,
                        },
                    )*
                )?
            ],
        }
    };
}

examples!(
    accordion[variants_and_slots],
    alert[appearances, interactive_slots],
    alert_dialog[intents_and_confirm],
    aspect_ratio[presets_and_media],
    attachment[upload_and_progress],
    audio_player[compact_and_minibar],
    avatar[status_and_badges, group_and_profile, sizes_and_fallbacks],
    badge[variants_and_surfaces, status_and_removable],
    breadcrumb[variants_and_sizes, collapsed_and_custom],
    bubble[conversation_and_typing],
    button[size, icon, states, groups_and_split],
    calendar[simple, internationalized, range, multi_month, unavailable_dates],
    card[variants_and_accents, slots_and_interactive, interactive_and_media],
    carousel[variants_and_indicators],
    chart[large_dataset, sparklines_and_kpi, donut_and_pie, financial_ohlc],
    checkbox[variants_and_cards, indeterminate_and_states],
    collapsible[controlled_and_nested],
    color_picker[swatches_and_controlled],
    combobox[controlled, disabled, dynamic, multi_and_grouped],
    command[dialog_and_intents],
    context_menu[groups_and_intents],
    data_grid[virtualized, column_controls, remote_server],
    date_picker[internationalized, range, multi_month, unavailable_dates],
    description_list[layouts_and_dense],
    dialog[sizes_and_placements, slots_and_states],
    diff[split_and_unified],
    drag_and_drop_list[removable],
    drawer[sides_and_slots],
    dropdown_menu[slots_and_intents],
    editor[modes_and_toolbar],
    field[validation_and_layouts],
    fieldset[disabled_and_grouped],
    form[auth, settings, multi_step],
    hover_card[sides_and_rich_profile],
    image[states_and_fallback],
    input[variants_and_sizes, slots_and_clearable],
    item[variant, size, image, group],
    kbd[sizes_and_groups],
    label[states_and_controls],
    markdown[gfm_and_live_preview],
    marker[highlights_and_annotations],
    menubar[shortcuts_and_submenus],
    message[roles_and_actions],
    message_scroller[autoscroll_and_stream],
    meter[thresholds_and_zones],
    navbar[nested_and_controlled],
    number_field[variants_and_affixes],
    otp_input[variants_and_states],
    pagination[variants_and_controls],
    pdf_viewer[sidebar_and_controls],
    popover[variants_and_slots],
    progress[tones_and_circular],
    qr_code[pay_and_receive, totp_authenticator, passcode_locked, scan_and_share, payloads_and_states, variants_and_secret],
    questionnaire[multi_step_and_validation],
    radio_group[cards_and_segmented],
    rating[variants_and_sizes],
    resizable[nested_and_directions],
    scroll_area[orientations_and_types],
    search_field[scoped_and_variants],
    select[multi, variants_and_slots],
    separator[orientations_and_labels],
    settings[sections_and_persistence],
    sheet[sides],
    sidebar(block)[floating, inset],
    skeleton[presets_and_animations],
    slider[dynamic_range, range, marks_and_tooltip],
    sound[effects_and_controls],
    spinner[variants_and_sizes],
    status_bar[sections_and_live_metrics],
    stepper[variants_and_states],
    switch[variants_and_slots],
    tabs[variants_and_layout, slots_and_closable],
    tag_group[multi, states],
    textarea[outline, fade, ghost],
    text_view[search_and_wrapping],
    dock[positions_and_magnification],
    grid_layout[responsive_dashboard],
    list[selection_and_metadata],
    theme[modes_and_tokens],
    time_field[formats_and_states],
    toast[types_and_actions],
    toggle[variants_and_states],
    toggle_group[single_and_multiple],
    toolbar[formatting_and_groups],
    tooltip[variants_and_shortcuts],
    tree_view[selection_and_expansion],
    video_player[compact_with_chapters],
    virtual_list[random_heights],
    world_map[choropleth],
);
