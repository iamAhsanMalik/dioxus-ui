//! Compile-time and SSR render coverage for all 65 compound `Namespace::Part`
//! modules exported by `dioxus_components`.

use dioxus::prelude::*;
use dioxus_components::{
    Accordion, Alert, AlertDialog, Attachment, Avatar, Badge, Breadcrumb, Bubble, Calendar, Card,
    Carousel, Chart, Collapsible, ColorPicker, Combobox, Command, ContextMenu, DatePicker,
    DescriptionList, Dialog, Diff, Dock, DragAndDropList, Drawer, DropdownMenu, Editor, Field,
    Fieldset, Form, GridLayout, HoverCard, Image, Item, Kbd, List, Marker, Menubar, Message,
    MessageScroller, Meter, Navbar, NumberField, OtpInput, Pagination, Popover, Questionnaire,
    RadioGroup, Rating, Resizable, Select, Settings, Sheet, Sidebar, Slider, StatusBar, Stepper,
    Tabs, TagGroup, TextView, Theme, TimeField, ToggleGroup, Toolbar, Tooltip, TreeView,
};

fn assert_non_empty_ssr(name: &str, app: fn() -> Element) {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        !html.trim().is_empty(),
        "expected non-empty SSR HTML for {name}, got empty string"
    );
}

#[test]
fn ssr_layout_and_surface_compound_namespaces() {
    assert_non_empty_ssr("Accordion", || {
        rsx! {
            Accordion::Root {
                Accordion::Item { index: 0usize,
                    Accordion::Trigger { "Section" }
                    Accordion::Content { "Body" }
                }
            }
        }
    });
    assert_non_empty_ssr("Card", || {
        rsx! {
            Card::Root {
                Card::Header {
                    Card::Title { "Summary" }
                    Card::Description { "Overview" }
                }
                Card::Content { "Details" }
                Card::Footer { "Footer" }
            }
        }
    });
    assert_non_empty_ssr("Collapsible", || {
        rsx! {
            Collapsible::Root {
                Collapsible::Trigger { "Toggle" }
                Collapsible::Content { "Hidden body" }
            }
        }
    });
    assert_non_empty_ssr("DescriptionList", || {
        rsx! {
            DescriptionList::Root {
                DescriptionList::Item {
                    DescriptionList::Term { "Version" }
                    DescriptionList::Details { "1.0.0" }
                }
            }
        }
    });
    assert_non_empty_ssr("Dock", || {
        rsx! {
            Dock::Root {
                Dock::Pane { id: "main".to_string(), default_tab: "code".to_string(),
                    Dock::Header {
                        Dock::TabList {
                            Dock::Tab { id: "code".to_string(), "main.rs" }
                        }
                        Dock::ZoomButton {}
                    }
                    Dock::Panel { tab_id: "code".to_string(), "Editor" }
                }
            }
        }
    });
    assert_non_empty_ssr("GridLayout", || {
        rsx! {
            GridLayout::Root {
                GridLayout::Item { id: "w1".to_string(), "Widget" }
            }
        }
    });
    assert_non_empty_ssr("Item", || {
        rsx! {
            Item::Group {
                Item::Root {
                    Item::Content {
                        Item::Title { "Item title" }
                        Item::Description { "Item description" }
                    }
                }
            }
        }
    });
    assert_non_empty_ssr("Resizable", || {
        rsx! {
            Resizable::Group {
                Resizable::Panel { index: 0usize, "Left" }
                Resizable::Handle { index: 0usize }
                Resizable::Panel { index: 1usize, "Right" }
            }
        }
    });
    assert_non_empty_ssr("Settings", || {
        rsx! {
            Settings::Root {
                Settings::Content {
                    Settings::Section { id: "general".to_string(),
                        Settings::Item {
                            Settings::ItemTitle { "Theme" }
                            Settings::ItemDescription { "Color mode" }
                        }
                    }
                }
            }
        }
    });
    assert_non_empty_ssr("Sidebar", || {
        rsx! {
            Sidebar::Provider {
                Sidebar::Root {
                    Sidebar::Header { "App" }
                    Sidebar::Content { "Nav" }
                    Sidebar::Footer { "User" }
                }
                Sidebar::Inset { "Main" }
            }
        }
    });
    assert_non_empty_ssr("StatusBar", || {
        rsx! {
            StatusBar::Root {
                StatusBar::Section {
                    StatusBar::Item { "Ready" }
                }
            }
        }
    });
    assert_non_empty_ssr("Theme", || {
        rsx! {
            Theme::Provider { sync_document: false,
                Theme::Toggle { "Toggle" }
            }
        }
    });
}

#[test]
fn ssr_navigation_and_menu_compound_namespaces() {
    assert_non_empty_ssr("Breadcrumb", || {
        rsx! {
            Breadcrumb::Root {
                Breadcrumb::List {
                    Breadcrumb::Item {
                        Breadcrumb::Page { "Home" }
                    }
                }
            }
        }
    });
    assert_non_empty_ssr("Command", || {
        rsx! {
            Command::Root {
                Command::Input {}
                Command::List {
                    Command::Item { value: "open".to_string(), "Open" }
                }
            }
        }
    });
    assert_non_empty_ssr("ContextMenu", || {
        rsx! {
            ContextMenu::Root {
                ContextMenu::Trigger { "Right click" }
                ContextMenu::Content {
                    ContextMenu::Item { index: 0usize, value: "copy".to_string(), "Copy" }
                }
            }
        }
    });
    assert_non_empty_ssr("DropdownMenu", || {
        rsx! {
            DropdownMenu::Root {
                DropdownMenu::Trigger { "Actions" }
                DropdownMenu::Content {
                    DropdownMenu::Item::<String> { index: 0usize, value: "edit".to_string(), "Edit" }
                }
            }
        }
    });
    assert_non_empty_ssr("Menubar", || {
        rsx! {
            Menubar::Root {
                Menubar::Menu { index: 0usize,
                    Menubar::Trigger { "File" }
                    Menubar::Content {
                        Menubar::Item { index: 0usize, value: "new".to_string(), "New" }
                    }
                }
            }
        }
    });
    assert_non_empty_ssr("Navbar", || {
        rsx! {
            Navbar::Root {
                Navbar::Nav { index: 0usize,
                    Navbar::Trigger { "Docs" }
                    Navbar::Content { "Links" }
                }
            }
        }
    });
    assert_non_empty_ssr("Pagination", || {
        rsx! {
            Pagination::Root {
                Pagination::Content {
                    Pagination::Item {
                        Pagination::Link { is_active: true, "1" }
                    }
                }
            }
        }
    });
    assert_non_empty_ssr("Stepper", || {
        rsx! {
            Stepper::Root {
                Stepper::Item { index: 0usize,
                    Stepper::Trigger {
                        Stepper::Indicator {}
                        Stepper::Title { "Step 1" }
                    }
                }
            }
        }
    });
    assert_non_empty_ssr("Tabs", || {
        rsx! {
            Tabs::Root { default_value: "a".to_string(),
                Tabs::List {
                    Tabs::Trigger { value: "a".to_string(), index: 0usize, "Tab A" }
                }
                Tabs::Content { value: "a".to_string(), index: 0usize, "Panel A" }
            }
        }
    });
    assert_non_empty_ssr("Toolbar", || {
        rsx! {
            Toolbar::Root {
                Toolbar::Group {
                    Toolbar::Button { index: 0usize, "Bold" }
                }
            }
        }
    });
    assert_non_empty_ssr("TreeView", || {
        rsx! {
            TreeView::Root {
                TreeView::Item { value: "src".to_string(),
                    TreeView::Trigger { "src" }
                }
            }
        }
    });
}

#[test]
fn ssr_forms_and_inputs_compound_namespaces() {
    assert_non_empty_ssr("Calendar", || rsx! { Calendar::Root {} });
    assert_non_empty_ssr("ColorPicker", || {
        rsx! {
            ColorPicker::Root {
                ColorPicker::Trigger { "Pick" }
                ColorPicker::Popover { "Palette" }
            }
        }
    });
    assert_non_empty_ssr("Combobox", || {
        rsx! {
            Combobox::Root::<String> {
                Combobox::Option::<String> { index: 0usize, value: "dioxus".to_string(), "Dioxus" }
            }
        }
    });
    assert_non_empty_ssr("DatePicker", || rsx! { DatePicker::Root {} });
    assert_non_empty_ssr("Field", || {
        rsx! {
            Field::Root {
                Field::Label { "Email" }
                Field::Control { placeholder: "name@example.com" }
            }
        }
    });
    assert_non_empty_ssr("Fieldset", || {
        rsx! {
            Fieldset::Root {
                Fieldset::Legend { "Profile" }
                div { "Fields" }
            }
        }
    });
    assert_non_empty_ssr("Form", || {
        rsx! {
            Form::Root {
                Form::Field { "Input" }
                Form::Actions { "Submit" }
            }
        }
    });
    assert_non_empty_ssr("NumberField", || {
        rsx! {
            NumberField::Root {
                NumberField::Group {
                    NumberField::Decrement { "-" }
                    NumberField::Input {}
                    NumberField::Increment { "+" }
                }
            }
        }
    });
    assert_non_empty_ssr("OtpInput", || {
        rsx! {
            OtpInput::Root {
                OtpInput::Group {
                    OtpInput::Slot { index: 0usize }
                }
            }
        }
    });
    assert_non_empty_ssr("RadioGroup", || {
        rsx! {
            RadioGroup::Root {
                RadioGroup::Item { value: "a".to_string(), index: 0usize, "Option A" }
            }
        }
    });
    assert_non_empty_ssr("Rating", || {
        rsx! {
            Rating::Root {
                Rating::Item { value: 1.0, "1" }
            }
        }
    });
    assert_non_empty_ssr("Select", || {
        rsx! {
            Select::Root::<String> {
                Select::Option::<String> {
                    index: 0usize,
                    value: "rust".to_string(),
                    text_value: "Rust".to_string(),
                    "Rust"
                }
            }
        }
    });
    assert_non_empty_ssr("Slider", || {
        rsx! {
            Slider::Root {
                div {}
            }
        }
    });
    assert_non_empty_ssr("TagGroup", || {
        rsx! {
            TagGroup::Root {
                TagGroup::Label { "Tags" }
                TagGroup::List {
                    TagGroup::Item { index: 0usize, value: "ui".to_string(), "UI" }
                }
            }
        }
    });
    assert_non_empty_ssr("TimeField", || {
        rsx! {
            TimeField::Root {
                TimeField::Segment { kind: TimeField::TimeSegmentKind::Hour }
            }
        }
    });
    assert_non_empty_ssr("ToggleGroup", || {
        rsx! {
            ToggleGroup::Root {
                ToggleGroup::Item { index: 0usize, "B" }
            }
        }
    });
}

#[test]
fn ssr_overlays_and_dialogs_compound_namespaces() {
    assert_non_empty_ssr("AlertDialog", || {
        rsx! {
            AlertDialog::Root { default_open: true,
                AlertDialog::Title { "Confirm" }
                AlertDialog::Description { "Proceed?" }
                AlertDialog::Actions {
                    AlertDialog::Cancel { "Cancel" }
                    AlertDialog::Action { "OK" }
                }
            }
        }
    });
    assert_non_empty_ssr("Dialog", || {
        rsx! {
            Dialog::Root { default_open: true,
                Dialog::Title { "Dialog" }
                Dialog::Description { "Details" }
            }
        }
    });
    assert_non_empty_ssr("Drawer", || {
        rsx! {
            Drawer::Root {
                Drawer::Trigger { "Open" }
                Drawer::Content {
                    Drawer::Title { "Drawer" }
                }
            }
        }
    });
    assert_non_empty_ssr("HoverCard", || {
        rsx! {
            HoverCard::Root {
                HoverCard::Trigger { "Hover" }
                HoverCard::Content { "Card" }
            }
        }
    });
    assert_non_empty_ssr("Popover", || {
        rsx! {
            Popover::Root {
                Popover::Trigger { "Open" }
                Popover::Content { "Body" }
            }
        }
    });
    assert_non_empty_ssr("Sheet", || {
        rsx! {
            Sheet::Root { default_open: true,
                Sheet::Header {
                    Sheet::Title { "Sheet" }
                    Sheet::Description { "Panel" }
                }
                Sheet::Footer {
                    Sheet::Close { "Close" }
                }
            }
        }
    });
    assert_non_empty_ssr("Tooltip", || {
        rsx! {
            Tooltip::Root {
                Tooltip::Trigger { "Info" }
                Tooltip::Content { "Tooltip text" }
            }
        }
    });
}

#[test]
fn ssr_data_ai_and_media_compound_namespaces() {
    assert_non_empty_ssr("Alert", || {
        rsx! {
            Alert::Root {
                Alert::Title { "Notice" }
                Alert::Description { "Saved" }
            }
        }
    });
    assert_non_empty_ssr("Attachment", || {
        rsx! {
            Attachment::List {
                Attachment::Item {
                    Attachment::Name { "report.pdf" }
                }
            }
        }
    });
    assert_non_empty_ssr("Avatar", || {
        rsx! {
            Avatar::Root {
                Avatar::Fallback { "DX" }
            }
        }
    });
    assert_non_empty_ssr("Badge", || rsx! { Badge::Root { "v1" } });
    assert_non_empty_ssr("Bubble", || {
        rsx! {
            Bubble::Root {
                Bubble::Content { "Hello" }
            }
        }
    });
    assert_non_empty_ssr("Carousel", || {
        rsx! {
            Carousel::Root { count: 1usize,
                Carousel::Viewport {
                    Carousel::Track {
                        Carousel::Slide { index: 0usize, "Slide 1" }
                    }
                }
            }
        }
    });
    assert_non_empty_ssr("Chart", || {
        rsx! {
            Chart::Root {
                Chart::Header {
                    Chart::Title { "Metrics" }
                }
                Chart::Canvas {}
            }
        }
    });
    assert_non_empty_ssr("Diff", || {
        rsx! {
            Diff::Root {
                original: "old".to_string(),
                modified: "new".to_string(),
                Diff::Header {
                    Diff::Title { "lib.rs" }
                }
                Diff::Body {}
            }
        }
    });
    assert_non_empty_ssr("DragAndDropList", || {
        rsx! {
            DragAndDropList::Root { items: vec![rsx! { "Task 1" }],
                DragAndDropList::Items { aria_label: "Tasks".to_string() }
            }
        }
    });
    assert_non_empty_ssr("Editor", || {
        rsx! {
            Editor::Root {
                Editor::Body {
                    Editor::Input {}
                }
            }
        }
    });
    assert_non_empty_ssr("Image", || {
        rsx! {
            Image::Root {
                Image::Fallback { "No image" }
            }
        }
    });
    assert_non_empty_ssr("Kbd", || {
        rsx! {
            Kbd::Group {
                Kbd::Root { "Ctrl" }
                Kbd::Root { "K" }
            }
        }
    });
    assert_non_empty_ssr("List", || {
        rsx! {
            List::Root {
                List::Content {
                    List::Item { value: "a".to_string(), "Item A" }
                }
            }
        }
    });
    assert_non_empty_ssr("Marker", || {
        rsx! {
            Marker::Root {
                Marker::Badge { "1" }
                Marker::Label { "Source" }
            }
        }
    });
    assert_non_empty_ssr("Message", || {
        rsx! {
            Message::Root {
                Message::Content { "Hi there" }
            }
        }
    });
    assert_non_empty_ssr("MessageScroller", || {
        rsx! {
            MessageScroller::Root {
                MessageScroller::Viewport {
                    MessageScroller::List { "Message 1" }
                }
            }
        }
    });
    assert_non_empty_ssr("Meter", || {
        rsx! {
            Meter::Root { value: 42.0,
                Meter::Label { "Storage" }
                Meter::Track {
                    Meter::Indicator {}
                }
            }
        }
    });
    assert_non_empty_ssr("Questionnaire", || {
        rsx! {
            Questionnaire::Root { total_steps: 1usize,
                Questionnaire::Step { index: 0usize, question_id: "q1".to_string(),
                    Questionnaire::Question { "Target?" }
                    Questionnaire::Option { value: "web".to_string(), "Web" }
                }
            }
        }
    });
    assert_non_empty_ssr("TextView", || {
        rsx! {
            TextView::Root { source: "# Hello".to_string(),
                TextView::Content {}
            }
        }
    });
}

#[test]
fn ssr_media_sound_data_and_new_compound_namespaces() {
    use dioxus_components::{
        AudioPlayer, DataGrid, Markdown, PdfViewer, QrCode, SearchField, Sound, VideoPlayer,
        VirtualList, WorldMap,
    };

    assert_non_empty_ssr("Sound", || {
        rsx! {
            Sound::Provider {
                Sound::Region {
                    Sound::Toggle {}
                    Sound::ProfilePicker {}
                }
            }
        }
    });
    assert_non_empty_ssr("VideoPlayer", || {
        rsx! {
            VideoPlayer::Root {
                src: "https://example.com/demo.mp4".to_string(),
                title: Some("Demo Video".to_string()),
                default_duration: 120.0,
            }
        }
    });
    assert_non_empty_ssr("AudioPlayer", || {
        rsx! {
            AudioPlayer::Root {
                tracks: vec![dioxus_primitives::AudioPlayer::AudioTrack {
                    id: "t1".into(),
                    title: "Track One".into(),
                    artist: "Studio".into(),
                    album: None,
                    src: "https://example.com/track.mp3".into(),
                    duration_secs: 180.0,
                    cover: None,
                }],
            }
        }
    });
    assert_non_empty_ssr("PdfViewer", || {
        rsx! {
            PdfViewer::Root {
                src: "https://example.com/manual.pdf".to_string(),
                title: "Manual".to_string(),
                total_pages: 5usize,
            }
        }
    });
    assert_non_empty_ssr("Markdown", || {
        rsx! {
            Markdown::Root {
                content: "# Title\n\n> [!TIP]\n> Ready ~~old~~ **new** [Docs](https://dioxuslabs.com)".to_string(),
                show_toc: true,
            }
        }
    });
    assert_non_empty_ssr("QrCode", || {
        rsx! {
            QrCode::Root {
                value: "https://dioxuslabs.com".to_string(),
            }
        }
    });
    assert_non_empty_ssr("SearchField", || {
        rsx! {
            SearchField::Root {
                default_value: "dioxus".to_string(),
            }
        }
    });
    assert_non_empty_ssr("DataGrid", || {
        let rows: std::rc::Rc<[String]> = std::rc::Rc::from(vec!["Alpha".to_string()]);
        let columns = vec![DataGrid::GridColumn::new("name", "Name", |r: &String| {
            let label = r.clone();
            rsx! { span { "{label}" } }
        })];
        rsx! {
            DataGrid::Root {
                rows,
                columns,
                row_id: |r: &String| r.clone(),
            }
        }
    });
    assert_non_empty_ssr("WorldMap", || {
        rsx! {
            WorldMap::Root {
                WorldMap::Canvas {}
            }
        }
    });
    assert_non_empty_ssr("VirtualList", || {
        rsx! {
            VirtualList::Root {
                count: 5usize,
                render_item: Callback::new(|i: usize| rsx! { div { "Row {i}" } }),
            }
        }
    });
}
