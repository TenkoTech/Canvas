//! Compose the drawing bar: which tools share a button, the order of the buttons and of
//! each button's menu, the tool that starts on each button, the group names and how the
//! menus open. Tenko draws every button from its own tools and keeps the armed tool, and
//! a tool a layout leaves out stays on a More button at the end of the bar.
use serde_json::{json, Value};

// Every tool in one flat order. A desktop that cannot draw groups keeps Tenko's
// own groups and orders them, and the tools inside them, by this list.
fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "diagram" => &["select", "direct", "arrow", "line", "pen", "add-anchor", "del-anchor", "diamond", "rect", "ellipse", "triangle", "parallelogram", "pentagon", "hexagon", "octagon", "star", "text", "place-backdrop", "backdrop-around-selection", "place-table", "place-markdown", "place-list", "place-kanban", "place-canvas"],
        "notes" => &["select", "direct", "place-kanban", "place-list", "place-markdown", "place-table", "place-canvas", "text", "place-backdrop", "backdrop-around-selection", "rect", "ellipse", "diamond", "triangle", "star", "hexagon", "pentagon", "octagon", "parallelogram", "arrow", "line", "pen", "add-anchor", "del-anchor"],
        "paths" => &["select", "direct", "pen", "add-anchor", "del-anchor", "line", "arrow", "ellipse", "rect", "star", "triangle", "diamond", "hexagon", "pentagon", "octagon", "parallelogram", "text", "place-backdrop", "backdrop-around-selection", "place-canvas", "place-markdown", "place-table", "place-list", "place-kanban"],
        _ => &["select", "direct", "rect", "ellipse", "triangle", "diamond", "parallelogram", "pentagon", "hexagon", "octagon", "star", "text", "pen", "line", "arrow", "add-anchor", "del-anchor", "place-backdrop", "backdrop-around-selection", "place-markdown", "place-table", "place-list", "place-kanban", "place-canvas"],
    }
}

// Every tool of the drawing bar. A misspelt name fails the render, so the bar never changes without notice.
const TOOLS: &[&str] = &[
    "select", "direct", "rect", "ellipse", "triangle", "diamond", "parallelogram", "pentagon", "hexagon",
    "octagon", "star", "text", "pen", "line", "arrow", "add-anchor", "del-anchor", "place-backdrop",
    "backdrop-around-selection", "place-markdown", "place-table", "place-list", "place-kanban", "place-canvas",
];

// One button of the drawing bar: the group's name, shown when you point at the button,
// and its tools, the button's menu from top to bottom. The first tool starts on the
// button, so it is never the one-shot "backdrop-around-selection". A group without a
// name takes the name of its first tool's group in Tenko's bar. A name has up to 36
// characters and starts with a letter or digit, or Tenko keeps its own groups.
// A layout has one to eight groups of one to twelve tools. "select" is required and a
// tool appears at most once. Tools left out share a More button at the end of the bar.
// The bar keeps its size when you change layouts, so six buttons, counting More, fill
// it exactly, as Tenko's six groups do. Resize the bar to fit any other number.
// Tenko's guided tour finds each of its own groups on the button holding that group's
// first tool ("select", "rect", "text", "pen", "place-backdrop", "place-markdown"), so
// keep "direct" with "select" and "arrow" with "pen" for its steps. The tour calls the
// buttons holding "select", "rect" and "pen" Cursors, Shapes and Draw, so leave them
// unnamed and start each with a tool of that group in Tenko's bar.
type Group = (Option<&'static str>, &'static [&'static str]);

// Tenko's own bar: Cursors, Shapes, Text, Draw, Backdrops and Widgets.
const STANDARD: &[Group] = &[
    (None, &["select", "direct"]),
    (None, &["rect", "ellipse", "triangle", "diamond", "parallelogram", "pentagon", "hexagon", "octagon", "star"]),
    (None, &["text"]),
    (None, &["pen", "line", "arrow", "add-anchor", "del-anchor"]),
    (None, &["place-backdrop", "backdrop-around-selection"]),
    (None, &["place-markdown", "place-table", "place-list", "place-kanban", "place-canvas"]),
];

// Arrows and lines lead, the flowchart shapes sit apart from the other polygons,
// and backdrops and widgets share one group.
const DIAGRAM: &[Group] = &[
    (None, &["select", "direct"]),
    (None, &["arrow", "line", "pen", "add-anchor", "del-anchor"]),
    (None, &["diamond", "rect", "ellipse", "parallelogram"]),
    (Some("Polygons"), &["triangle", "pentagon", "hexagon", "octagon", "star"]),
    (None, &["text"]),
    (Some("Boards"), &["place-backdrop", "backdrop-around-selection", "place-table", "place-markdown", "place-list", "place-kanban", "place-canvas"]),
];

// Markdown notes and text together, the board widgets beside them, lines last.
const NOTES: &[Group] = &[
    (None, &["select", "direct"]),
    (Some("Notes"), &["place-markdown", "text"]),
    (Some("Boards"), &["place-kanban", "place-list", "place-table", "place-canvas"]),
    (None, &["place-backdrop", "backdrop-around-selection"]),
    (None, &["rect", "ellipse", "diamond", "triangle", "star", "hexagon", "pentagon", "octagon", "parallelogram"]),
    (None, &["arrow", "line", "pen", "add-anchor", "del-anchor"]),
];

// Direct Select starts the first group, with Select and the anchor tools, and the pen follows.
const PATHS: &[Group] = &[
    (None, &["direct", "select", "add-anchor", "del-anchor"]),
    (None, &["pen", "line", "arrow"]),
    (None, &["ellipse", "rect", "star", "triangle", "diamond", "hexagon", "pentagon", "octagon", "parallelogram"]),
    (None, &["text"]),
    (None, &["place-backdrop", "backdrop-around-selection"]),
    (None, &["place-canvas", "place-markdown", "place-table", "place-list", "place-kanban"]),
];

fn palette(layout: &str) -> &'static [Group] {
    match layout {
        "diagram" => DIAGRAM,
        "notes" => NOTES,
        "paths" => PATHS,
        _ => STANDARD,
    }
}

// Declare the groups after the flat order and the menu timings. Tenko draws each
// button from its own tools, icons and titles, so the labels are ignored.
fn declare(nodes: &mut Vec<Value>, groups: &[Group]) -> Result<(), String> {
    if groups.is_empty() || groups.len() > 8 {
        return Err("A drawing layout has one to eight groups".into());
    }
    let mut placed: Vec<&str> = Vec::new();
    for (_, tools) in groups {
        if tools.is_empty() || tools.len() > 12 || tools[0] == "backdrop-around-selection" {
            return Err("Each group has one to twelve tools and starts with one that arms".into());
        }
        for &tool in tools.iter() {
            if !TOOLS.contains(&tool) {
                return Err(format!("Unknown drawing tool: {tool}"));
            }
            if placed.contains(&tool) {
                return Err(format!("Drawing tool listed twice: {tool}"));
            }
            placed.push(tool);
        }
    }
    if !placed.contains(&"select") {
        return Err("A drawing layout keeps the select tool".into());
    }
    nodes.push(json!({"id":"palette", "kind":"column", "parent":null, "props":{}}));
    for (index, &(name, tools)) in groups.iter().enumerate() {
        let row = format!("palette.{}", index + 1);
        nodes.push(json!({"id":row, "kind":"row", "parent":"palette", "props":{}}));
        if let Some(name) = name {
            nodes.push(json!({"id":format!("{row}.name"), "kind":"text", "parent":row, "props":{"text":name}}));
        }
        for tool in tools {
            nodes.push(json!({"id":format!("{row}.{tool}"), "kind":"button", "parent":row, "props":{"action":tool, "label":tool}}));
        }
    }
    Ok(())
}

/// A second request to Canvas's public widget. All tool actions and the
/// selected shape stay in the host. Only the drawing preferences are read.
pub(super) fn render(input: &Value) -> Result<String, String> {
    let settings = &input["settings"];
    let layout = settings["draw-layout"].as_str().unwrap_or_default();
    let mut nodes = vec![json!({"id":"tools","parent":null,"kind":"row","props":{"wrap":true}})];
    for &id in tools(layout) {
        nodes.push(json!({"id":id,"parent":"tools","kind":"button",
            "props":{"action":id,"label":id,"size":"compact"}}));
    }
    if input["drawingMenusVersion"] == 1 {
        let hover = match settings["draw-menus"].as_str() {
            Some("manual") => 0,
            Some("deliberate") => 450,
            Some("fast") => 60,
            _ => 120,
        };
        let hold = settings["draw-hold"].as_u64().unwrap_or(400).clamp(250, 1500);
        let preferences = json!({"hover":hover, "hold":hold});
        nodes.push(json!({
            "id":"menus", "kind":"text", "parent":"tools", "props":{"text":preferences.to_string()}
        }));
        if input["drawingPaletteVersion"].as_u64().is_some_and(|version| version >= 1) {
            declare(&mut nodes, palette(layout))?;
        }
    }
    Ok(json!({"version":4,"nodes":nodes}).to_string())
}
