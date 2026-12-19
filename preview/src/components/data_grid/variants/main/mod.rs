use std::rc::Rc;

use dioxus_components::data_grid::{Aggregate, DataGrid, GridColumn};
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
struct TeamMember {
    id: u32,
    name: String,
    role: String,
    score: i64,
}

#[component]
pub fn Demo() -> Element {
    let mut members = use_signal(|| {
        vec![
            TeamMember { id: 1, name: "Charlie".into(), role: "Engineer".into(), score: 85 },
            TeamMember { id: 2, name: "Alice".into(), role: "Designer".into(), score: 95 },
            TeamMember { id: 3, name: "Bob".into(), role: "Product".into(), score: 70 },
            TeamMember { id: 4, name: "Diana".into(), role: "Engineer".into(), score: 90 },
            TeamMember { id: 5, name: "Evan".into(), role: "QA".into(), score: 80 },
            TeamMember { id: 6, name: "Fiona".into(), role: "Ops".into(), score: 88 },
        ]
    });
    let mut last_edit = use_signal(String::new);

    let rows: Rc<[TeamMember]> = members().into();
    let columns = vec![
        GridColumn::new("name", "Name", |r: &TeamMember| rsx! { "{r.name}" })
            .sortable(|r| r.name.clone())
            .editable(|r| r.name.clone()),
        GridColumn::new("role", "Role", |r: &TeamMember| rsx! { "{r.role}" })
            .sortable(|r| r.role.clone()),
        GridColumn::new("score", "Score", |r: &TeamMember| rsx! { "{r.score}" })
            .sortable_num(|r| r.score as f64)
            .aggregate(Aggregate::Sum),
    ];

    rsx! {
        div { style: "width: 100%; max-width: 48rem; display: flex; flex-direction: column; gap: 0.5rem;",
            DataGrid::<TeamMember> {
                rows,
                columns,
                row_id: |r: &TeamMember| r.id.to_string(),
                page_size: 4,
                selectable: true,
                show_totals: true,
                export_csv_filename: Some("team.csv"),
                search_text: Some((|r: &TeamMember| format!("{} {}", r.name, r.role)) as fn(&TeamMember) -> String),
                search_placeholder: "Search members...".to_string(),
                on_cell_edit: move |(row_id, col_id, value): (String, &'static str, String)| {
                    last_edit.set(format!("{row_id}:{col_id}={value}"));
                    if col_id == "name" {
                        if let Ok(id) = row_id.parse::<u32>() {
                            members.with_mut(|list| {
                                if let Some(item) = list.iter_mut().find(|m| m.id == id) {
                                    item.name = value;
                                }
                            });
                        }
                    }
                },
            }
            if !last_edit().is_empty() {
                p { "data-grid-last-edit": "{last_edit()}", "Last edit: {last_edit()}" }
            }
        }
    }
}
