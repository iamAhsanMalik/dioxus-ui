use dioxus::prelude::*;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Settings as SettingsPrimitive,
};

#[css_module("/src/components/settings/style.css")]
pub struct Styles;

#[component]
pub fn Settings(mut props: SettingsPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_settings
        }),
        props.attributes,
    ]);
    SettingsPrimitive::Root(props)
}

#[component]
pub fn SettingsSearch(mut props: SettingsPrimitive::SearchProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(input {
            class: Styles::dx_settings_search
        }),
        props.attributes,
    ]);
    SettingsPrimitive::Search(props)
}

#[component]
pub fn SettingsSidebar(mut props: SettingsPrimitive::SidebarProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(nav {
            class: Styles::dx_settings_sidebar
        }),
        props.attributes,
    ]);
    SettingsPrimitive::Sidebar(props)
}

#[component]
pub fn SettingsNavItem(mut props: SettingsPrimitive::NavItemProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_settings_nav_item
        }),
        props.attributes,
    ]);
    SettingsPrimitive::NavItem(props)
}

#[component]
pub fn SettingsContent(mut props: SettingsPrimitive::ContentProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_settings_content
        }),
        props.attributes,
    ]);
    SettingsPrimitive::Content(props)
}

#[component]
pub fn SettingsSection(mut props: SettingsPrimitive::SectionProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(section {
            class: Styles::dx_settings_section
        }),
        props.attributes,
    ]);
    SettingsPrimitive::Section(props)
}

#[component]
pub fn SettingsGroup(mut props: SettingsPrimitive::GroupProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_settings_group
        }),
        props.attributes,
    ]);
    SettingsPrimitive::Group(props)
}

#[component]
pub fn SettingsItem(mut props: SettingsPrimitive::ItemProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_settings_item
        }),
        props.attributes,
    ]);
    SettingsPrimitive::Item(props)
}

#[component]
pub fn SettingsItemTitle(mut props: SettingsPrimitive::ItemTitleProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_settings_item_title
        }),
        props.attributes,
    ]);
    SettingsPrimitive::ItemTitle(props)
}

#[component]
pub fn SettingsItemDescription(mut props: SettingsPrimitive::ItemDescriptionProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(p {
            class: Styles::dx_settings_item_description
        }),
        props.attributes,
    ]);
    SettingsPrimitive::ItemDescription(props)
}

#[component]
pub fn SettingsItemControl(mut props: SettingsPrimitive::ItemControlProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_settings_item_control
        }),
        props.attributes,
    ]);
    SettingsPrimitive::ItemControl(props)
}
