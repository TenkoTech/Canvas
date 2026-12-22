//! The host supplies trusted action labels, validates current availability
//! and acts only on the user's choice. This widget receives settings alone.
//! The drawing toolbar is independently editable in draw.rs.
mod draw;

use serde_json::{json, Value};

wit_bindgen::generate!({
    path: ["wit/public-services-v1.wit",
           "wit/public-widget-v1.wit"],
    world: "nucleus:public-widget/public-widget-world@1.0.0",
    generate_all,
});

struct Plugin;
export!(Plugin);

type Tool = (&'static str, &'static str);
const FRAME: Tool = ("frame-all", "Frame all");
const FOCUS: Tool = ("frame-selection", "Frame selection");
const ZOOM_IN: Tool = ("zoom-in", "Zoom in");
const ZOOM_OUT: Tool = ("zoom-out", "Zoom out");
const ACTUAL: Tool = ("actual-size", "Actual size");
const NOTE: Tool = ("add-note", "Add note");
const BACKDROP: Tool = ("add-backdrop", "New backdrop");
const CLEAR: Tool = ("clear-selection", "Clear selection");
const NAVIGATION: &[Tool] = &[FRAME, FOCUS, ZOOM_IN, ZOOM_OUT, ACTUAL];
const EDITING: &[Tool] = &[NOTE, BACKDROP];
const ROW: Tool = ("arrange-row", "Arrange in a row");
const COLUMN: Tool = ("arrange-column", "Arrange in a column");
const GRID: Tool = ("arrange-grid", "Arrange in a grid");
const ARRANGE: &[Tool] = &[ROW, COLUMN, GRID];
const HISTORY: &[Tool] = &[("undo", "Undo"), ("redo", "Redo")];
const FOLLOW: [Tool; 4] = [
    ("follow-right", "Follow right"), ("follow-down", "Follow down"),
    ("follow-left", "Follow left"), ("follow-up", "Follow up"),
];
const BRANCH: [Tool; 4] = [
    ("branch-right", "Branch right"), ("branch-down", "Branch down"),
    ("branch-left", "Branch left"), ("branch-up", "Branch up"),
];

// A menu command owns its preference. Every shortcut invokes that same
// command. Older hosts still recognize its action and use their defaults.
fn button_id(group: &str, action: &str, settings: &Value) -> String {
    match (group, action) {
        ("create", "add-note") => {
            let (width, height) = match settings["note-size"].as_str() {
                Some("small") => (280, 180),
                Some("large") => (600, 440),
                Some("custom") => (
                    settings["note-width"].as_u64().unwrap_or(400).clamp(160, 2400),
                    settings["note-height"].as_u64().unwrap_or(300).clamp(96, 1600),
                ),
                _ => (400, 300),
            };
            format!("canvas-v1.add-note.{width}.{height}")
        }
        ("arrange", "arrange-row" | "arrange-column" | "arrange-grid") => {
            let gap = settings["card-gap"].as_u64().unwrap_or(48).min(512);
            if action == "arrange-grid" {
                let columns = settings["grid-columns"].as_u64().unwrap_or(3).clamp(2, 12);
                format!("canvas-v1.{action}.{gap}.{columns}")
            } else {
                format!("canvas-v1.{action}.{gap}")
            }
        }
        ("camera", "zoom-in" | "zoom-out") => {
            let step = settings["zoom-step"].as_u64().unwrap_or(25).clamp(5, 200);
            format!("canvas-v1.{action}.{step}")
        }
        _ => format!("{group}.{action}"),
    }
}

fn row(nodes: &mut Vec<Value>, id: &str, tools: &[Tool], settings: &Value) {
    nodes.push(json!({
        "id": id, "parent": "canvas-workspace", "kind": "row", "props": {}
    }));
    for &(action, label) in tools {
        nodes.push(json!({
            "id": button_id(id, action, settings), "parent": id, "kind": "button",
            "props": {"action": action, "label": label, "size": "compact"}
        }));
    }
}

fn canvas_tools(settings: &Value) -> String {
    let mut nodes = vec![json!({
        "id": "canvas-workspace", "parent": null, "kind": "column", "props": {"gap": "small"}
    })];
    let mut follow = FOLLOW;
    let mut branch = BRANCH;
    let direction = match settings["direction"].as_str() {
        Some("down") => 1,
        Some("left") => 2,
        Some("up") => 3,
        _ => 0,
    };
    follow.rotate_left(direction);
    branch.rotate_left(direction);

    // The command menu also defines the complete set of eligible shortcuts.
    let camera = ("camera", NAVIGATION);
    let edit = ("create", EDITING);
    let history = ("history", HISTORY);
    let arrange = ("arrange", ARRANGE);
    let connect = ("branch", branch.as_slice());
    let travel = ("follow", follow.as_slice());
    let selection = ("selection", &[CLEAR][..]);
    let layout = settings["layout"].as_str().unwrap_or("all");
    let groups = match layout {
        "navigate" => vec![camera, travel, selection],
        "arrange" => vec![arrange, edit, history, camera, connect, travel, selection],
        "edit-first" => vec![edit, arrange, history, camera, connect, travel, selection],
        "outline" => vec![connect, travel, edit, arrange, camera, selection, history],
        _ => vec![camera, edit, arrange, connect, travel, selection, history],
    };
    for (id, tools) in groups {
        row(&mut nodes, id, tools, settings);
    }

    // Both contexts are declared up front. No document or selection ever has
    // to be sent to this component, including when a canvas changes hands.
    let navigation_only = layout == "navigate";
    match settings["toolbar"].as_str() {
        Some("menu") => {}
        Some("camera") => {
            let fixed = [FRAME, ZOOM_OUT, ZOOM_IN, ACTUAL];
            row(&mut nodes, "toolbar", &fixed, settings);
            row(&mut nodes, "selection-toolbar", &fixed, settings);
        }
        _ if navigation_only => {
            row(&mut nodes, "toolbar", &[FRAME, ZOOM_OUT, ZOOM_IN], settings);
            row(&mut nodes, "selection-toolbar", &[FOCUS, follow[0], CLEAR], settings);
        }
        _ => {
            let primary = if matches!(layout, "outline" | "edit-first") {
                [NOTE, BACKDROP, FRAME]
            } else {
                [FRAME, NOTE, BACKDROP]
            };
            let selected = if layout == "arrange" {
                [FOCUS, ROW, COLUMN, GRID]
            } else if layout == "outline" {
                [branch[0], follow[0], FOCUS, CLEAR]
            } else {
                [FOCUS, branch[0], BACKDROP, CLEAR]
            };
            row(&mut nodes, "toolbar", &primary, settings);
            row(&mut nodes, "selection-toolbar", &selected, settings);
        }
    }
    if settings["context-menu"].as_bool().unwrap_or(true) {
        if navigation_only {
            row(&mut nodes, "canvas-context", &[FRAME, ACTUAL], settings);
            row(&mut nodes, "selection-context", &[FOCUS, follow[0], CLEAR], settings);
        } else {
            row(&mut nodes, "canvas-context", &[NOTE, BACKDROP, FRAME, ACTUAL], settings);
            let shortcuts = if layout == "arrange" { [FOCUS, ROW, COLUMN, GRID] }
                else { [FOCUS, branch[0], follow[0], BACKDROP] };
            row(&mut nodes, "selection-context", &shortcuts, settings);
        }
    }
    json!({"version": 4, "nodes": nodes}).to_string()
}

// A plan covers every selection size in advance. Each pair is a numbered
// column and row, never a card ID or document coordinate. Change the route
// through these cells to customize packing without asking for document access.
fn grid_slot(i: usize, columns: usize, pattern: &str) -> (usize, usize) {
    let row = i / columns;
    let column = i % columns;
    let reverse = match pattern {
        "snake" => row % 2 == 1,
        "right" => true,
        "snake-right" => row % 2 == 0,
        _ => false,
    };
    (if reverse { columns - column - 1 } else { column }, row)
}

fn placements(settings: &Value) -> String {
    let columns = settings["grid-columns"].as_u64().unwrap_or(3).clamp(2, 12) as usize;
    let pattern = settings["grid-pattern"].as_str().unwrap_or("rows");
    let align = match settings["card-alignment"].as_str() {
        Some("center") => "center",
        Some("end") => "end",
        _ => "start",
    };
    let mut nodes = vec![json!({"id":"canvas-placements","parent":null,"kind":"column","props":{}})];
    for &(tool, _) in ARRANGE {
        let horizontal = tool == ROW.0;
        let order = match settings["card-order"].as_str() {
            Some("selection") => "selection",
            Some("reverse") if horizontal => "reverse-x",
            Some("reverse") => "reverse-y",
            _ if horizontal => "x",
            _ => "y",
        };
        let mut plan = format!("{order} {align}");
        for i in 0..96 {
            let (x, y) = if tool == ROW.0 { (i, 0) }
                else if tool == COLUMN.0 { (0, i) }
                else { grid_slot(i, columns, pattern) };
            plan.push_str(&format!(" {x},{y}"));
        }
        nodes.push(json!({"id":tool,"parent":"canvas-placements","kind":"text","props":{"text":plan}}));
    }
    json!({"version":4, "nodes":nodes}).to_string()
}

// At a given size choose the new item's position in the stack and which
// connection to follow. Both choices use zero-based indexes. The actual
// number of neighbors and the entire scene remain private to the editor.
fn connection_slots(last: usize, settings: &Value) -> (usize, usize) {
    let insert = match settings["branch-placement"].as_str() {
        Some("first") => 0,
        Some("middle") => last / 2,
        Some("alternate") if last % 2 == 0 => 0,
        _ => last,
    };
    let follow = match settings["follow-order"].as_str() {
        Some("last") => last,
        Some("middle") => last / 2,
        _ => 0,
    };
    (insert, follow)
}

fn connections(settings: &Value) -> String {
    let align = match settings["branch-align"].as_str() {
        Some("start") => "start",
        Some("end") => "end",
        _ => "center",
    };
    let mut insert = vec![align.to_owned()];
    let mut follow = Vec::with_capacity(96);
    for last in 0..96 {
        let (slot, neighbor) = connection_slots(last, settings);
        insert.push(slot.to_string());
        follow.push(neighbor.to_string());
    }
    json!({"version":4,"nodes":[
        {"id":"canvas-connections","parent":null,"kind":"column","props":{}},
        {"id":"insert","parent":"canvas-connections","kind":"text","props":{"text":insert.join(" ")}},
        {"id":"follow","parent":"canvas-connections","kind":"text","props":{"text":follow.join(" ")}}
    ]}).to_string()
}

// Canvas chrome v1 arranges the rest of Canvas, again from settings alone.
// Tenko keeps every caption, icon, Help target, availability check and
// command, skips an entry the clicked item cannot use, and adds back Delete
// and Canvas settings. Each list below is top to bottom.

// Right-click menus: empty space, a card, a backdrop, and a drawing or other
// item. "shortcuts" stands for the right-click shortcuts chosen in Settings,
// the same ones canvas_tools() gives older desktops, and "|" is a divider.
const CANVAS_MENU: &[&str] = &["shortcuts", "|", "frame-all", "new-backdrop", "|", "canvas-settings"];
const CARD_MENU: &[&str] = &[
    "shortcuts", "|", "edit-text", "bookmark", "rerender", "embed-new-child", "embed-link", "|", "delete",
];
const BACKDROP_MENU: &[&str] = &["shortcuts", "|", "rename", "copy-instance-link", "bookmark", "rerender", "|", "delete"];
const ITEM_MENU: &[&str] = &["shortcuts", "|", "bookmark"];

// Canvas tools menu: every command group, then the ones shown as a submenu.
// The others are listed inline. A group this layout does not show is ignored.
const GROUPS: &[&str] = &["camera", "create", "arrange", "history", "selection", "follow", "branch"];
const SUBMENUS: &[&str] = &["arrange", "branch", "follow"];

// The Canvas library: its two buttons, its parts and the details after each
// file name. Tenko keeps both buttons and the Recent list.
const LIBRARY_ACTIONS: &[(&str, &str)] = &[("create", "New canvas"), ("open", "Open canvas")];
const LIBRARY_PARTS: &[&str] = &["heading", "favorites", "recent"];
const LIBRARY_DETAILS: &[(&str, &str)] = &[("type", "Type"), ("size", "Size"), ("modified", "Modified")];

// "standard" moves the shortcuts after Tenko's own entries, just before the
// last part (Delete or Canvas settings). "compact" leaves out the dividers.
fn arranged(table: &[&'static str], order: &str) -> Vec<&'static str> {
    let mut entries = table.to_vec();
    if order == "standard" {
        if let Some(at) = entries.iter().position(|entry| *entry == "shortcuts") {
            entries.remove(at);
            if entries.get(at) == Some(&"|") {
                entries.remove(at);
            }
            let end = entries.iter().rposition(|entry| *entry == "|").unwrap_or(entries.len());
            entries.insert(end, "shortcuts");
            entries.insert(end, "|");
        }
    }
    if order == "compact" {
        entries.retain(|entry| *entry != "|");
    }
    entries
}

// The actions of one of canvas_tools()'s rows, in order.
fn row_actions(workspace: &Value, row: &str) -> Vec<String> {
    let nodes = workspace["nodes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    nodes.iter()
        .filter(|node| node["parent"] == row)
        .filter_map(|node| node["props"]["action"].as_str().map(str::to_owned))
        .collect()
}

fn column(nodes: &mut Vec<Value>, id: &str, entries: &[&str], shortcuts: &[String]) {
    nodes.push(json!({"id": id, "parent": "canvas-chrome", "kind": "column", "props": {}}));
    let mut placed: Vec<String> = Vec::new();
    let (mut dividers, mut divide) = (0, false);
    for &entry in entries {
        if entry == "|" {
            // A divider only ever separates two entries.
            divide = !placed.is_empty();
            continue;
        }
        let actions: Vec<String> = if entry == "shortcuts" { shortcuts.to_vec() } else { vec![entry.to_owned()] };
        for action in actions {
            // New backdrop is one entry, whichever list names it.
            let key = if action == "add-backdrop" { "new-backdrop".to_owned() } else { action.clone() };
            if placed.contains(&key) {
                continue;
            }
            placed.push(key);
            if divide {
                dividers += 1;
                nodes.push(json!({"id": format!("{id}.s{dividers}"), "parent": id, "kind": "divider", "props": {}}));
                divide = false;
            }
            nodes.push(json!({
                "id": format!("{id}.{action}"), "parent": id, "kind": "button",
                "props": {"action": action, "label": action}
            }));
        }
    }
}

// The library follows the shared library view of Tenko's document launchers.
fn library(nodes: &mut Vec<Value>) {
    nodes.push(json!({"id": "tools", "parent": null, "kind": "row", "props": {}}));
    nodes.push(json!({"id": "tools.library", "parent": "tools", "kind": "row", "props": {}}));
    for &(action, label) in LIBRARY_ACTIONS {
        nodes.push(json!({
            "id": format!("tools.library.{action}"), "parent": "tools.library", "kind": "button",
            "props": {"action": action, "label": label}
        }));
    }
    nodes.push(json!({"id": "library", "parent": null, "kind": "column", "props": {}}));
    nodes.push(json!({"id": "library.columns", "parent": "library", "kind": "row", "props": {}}));
    for &(field, caption) in LIBRARY_DETAILS {
        nodes.push(json!({
            "id": format!("library.columns.{field}"), "parent": "library.columns", "kind": "text",
            "props": {"text": caption}
        }));
    }
    // The heading is one block. Each list is a column that ends with its row.
    for &part in LIBRARY_PARTS {
        let id = format!("library.{part}");
        let kind = if part == "heading" { "row" } else { "column" };
        nodes.push(json!({"id": id, "parent": "library", "kind": kind, "props": {}}));
        if part != "heading" {
            nodes.push(json!({"id": format!("{id}.row"), "parent": id, "kind": "row", "props": {}}));
        }
    }
}

fn chrome(settings: &Value) -> String {
    // The right-click shortcuts are read from canvas_tools(), so an edit there
    // reaches older desktops and Canvas chrome alike.
    let workspace: Value = serde_json::from_str(&canvas_tools(settings)).unwrap_or_default();
    let canvas = row_actions(&workspace, "canvas-context");
    let selected = row_actions(&workspace, "selection-context");
    let order = settings["context-layout"].as_str().unwrap_or("shortcuts");
    let mut nodes = vec![json!({"id": "canvas-chrome", "parent": null, "kind": "column", "props": {}})];
    nodes.push(json!({"id": "menu", "parent": "canvas-chrome", "kind": "column", "props": {}}));
    for &group in GROUPS {
        let text = if SUBMENUS.contains(&group) { "submenu" } else { "inline" };
        nodes.push(json!({"id": format!("menu.{group}"), "parent": "menu", "kind": "text", "props": {"text": text}}));
    }
    let menus: [(&str, &[&'static str], &[String]); 4] = [
        ("context-canvas", CANVAS_MENU, &canvas),
        ("context-card", CARD_MENU, &selected),
        ("context-backdrop", BACKDROP_MENU, &selected),
        ("context-item", ITEM_MENU, &selected),
    ];
    for (id, table, shortcuts) in menus {
        column(&mut nodes, id, &arranged(table, order), shortcuts);
    }
    library(&mut nodes);
    json!({"version": 4, "nodes": nodes}).to_string()
}

impl exports::nucleus::public_widget::widget::Guest for Plugin {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget API".into()) }
    }

    fn render(_id: String, raw: String) -> Result<String, String> {
        let props: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        if props["surface"] == "drawing" {
            return draw::render(&props);
        }
        if props["canvas"]["context"] == "connections" {
            if props["canvas"]["version"] != 1 { return Err("Unsupported connection request".into()); }
            return Ok(connections(&props["settings"]));
        }
        if props["canvas"]["context"] == "placements" {
            if props["canvas"]["version"] != 1 { return Err("Unsupported placement request".into()); }
            return Ok(placements(&props["settings"]));
        }
        if props["canvas"]["context"] == "chrome" {
            if props["canvas"]["version"] != 1 { return Err("Unsupported chrome request".into()); }
            return Ok(chrome(&props["settings"]));
        }
        Ok(canvas_tools(&props["settings"]))
    }

    fn on_event(_id: String, raw: String) -> Result<Option<String>, String> {
        let event: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        if event["type"] == "host-context" && event["resource"] == "settings" {
            Ok(Some(canvas_tools(&event["values"])))
        } else {
            Ok(None)
        }
    }
}
