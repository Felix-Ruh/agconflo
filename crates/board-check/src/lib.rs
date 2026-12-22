//! A workflow's planning board normalized into a snapshot, and the snapshot set against the needs
//! that record it, both ways: each element its one need, each need its element, the two alike.

use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub mod built;

/// The fields of an element the snapshot keeps; the rest of an export is the artifact's own.
const KEPT: [&str; 12] = [
    "type", "kind", "color", "text", "x", "y", "w", "h", "from", "to", "label", "dash",
];

/// The colour of an arrow taken only in a run that asks its caller, as the legend draws it.
const ASKING: &str = "#e879a6";

// @An export normalized into the snapshot the check compares,TRACE_LIB_NORMALIZE,trace,[],[DEC_BOARD_SNAPSHOT_KEPT]
/// The snapshot of an export holding one JSON document a line, each an element's `id` and `data`:
/// the kept fields of every element under its id, in the ids' order.
pub fn normalize(export: &str) -> Result<Value, String> {
    let mut elements = BTreeMap::new();
    for (index, line) in export.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let at = index + 1;
        let document: Value =
            serde_json::from_str(line).map_err(|error| format!("line {at}: not JSON: {error}"))?;
        let id = document
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("line {at}: no id"))?;
        let data = document
            .get("data")
            .and_then(Value::as_object)
            .ok_or_else(|| format!("line {at}: no data for {id}"))?;
        if data.get("type").and_then(Value::as_str).is_none() {
            return Err(format!("line {at}: no type for {id}"));
        }
        let kept: Map<String, Value> = data
            .iter()
            .filter(|(key, _)| KEPT.contains(&key.as_str()))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        if elements
            .insert(id.to_owned(), Value::Object(kept))
            .is_some()
        {
            return Err(format!("line {at}: {id} a second time"));
        }
    }
    Ok(serde_json::json!({ "elements": elements }))
}

/// Where an element lies: a point for a text, a box for the rest.
#[derive(Clone, Copy, Debug)]
struct Area {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Area {
    fn holds(self, inner: Area) -> bool {
        self.x <= inner.x
            && self.y <= inner.y
            && inner.x + inner.w <= self.x + self.w
            && inner.y + inner.h <= self.y + self.h
    }

    fn overlaps(self, other: Area) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

/// One element of the snapshot.
struct Element<'a> {
    id: &'a str,
    data: &'a Map<String, Value>,
}

impl Element<'_> {
    fn field(&self, name: &str) -> &str {
        self.data.get(name).and_then(Value::as_str).unwrap_or("")
    }

    fn kind(&self) -> &str {
        self.field("type")
    }

    fn area(&self) -> Option<Area> {
        let number = |name: &str| self.data.get(name).and_then(Value::as_f64);
        Some(Area {
            x: number("x")?,
            y: number("y")?,
            w: number("w").unwrap_or(0.0),
            h: number("h").unwrap_or(0.0),
        })
    }
}

/// One need recording an element, as the graph's query gives it.
#[derive(Debug)]
struct Need {
    id: String,
    kind: String,
    board: String,
    fields: BTreeMap<&'static str, String>,
    links: BTreeMap<&'static str, Vec<String>>,
}

const FIELDS: [&str; 6] = [
    "title",
    "content",
    "step_kind",
    "part_kind",
    "flow_kind",
    "carries",
];
const LINKS: [&str; 3] = ["within", "leaves", "enters"];

fn needs_of(query: &Value) -> Result<Vec<Need>, String> {
    let rows = query.as_array().ok_or("the needs are no JSON array")?;
    rows.iter()
        .map(|row| {
            let text = |name: &str| row.get(name).and_then(Value::as_str).map(str::to_owned);
            let id = text("id").ok_or("a need without an id")?;
            let mut fields = BTreeMap::new();
            for name in FIELDS {
                if let Some(value) = text(name) {
                    fields.insert(name, value);
                }
            }
            let mut links = BTreeMap::new();
            for name in LINKS {
                let mut targets: Vec<String> = row
                    .get(name)
                    .and_then(Value::as_array)
                    .map(|targets| {
                        targets
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                targets.sort();
                links.insert(name, targets);
            }
            Ok(Need {
                kind: text("type").unwrap_or_default(),
                board: text("board").unwrap_or_default(),
                id,
                fields,
                links,
            })
        })
        .collect()
}

/// A block's title: its text's first line without its bold and its marker of being new.
fn title_of(text: &str) -> String {
    let first = text.lines().next().unwrap_or("").replace("**", "");
    let first = first.trim();
    first
        .strip_suffix(" (new)")
        .unwrap_or(first)
        .trim()
        .to_owned()
}

/// Text compared line by line, each without the blanks it ends with.
fn tidy(text: &str) -> String {
    text.trim()
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The need type an element is recorded as.
fn need_type(kind: &str) -> Option<&'static str> {
    match kind {
        "shape" => Some("step"),
        "container" => Some("part"),
        "arrow" => Some("flow"),
        "text" => Some("mark"),
        _ => None,
    }
}

fn step_kind(shape: &str, colour: &str) -> Option<&'static str> {
    match (shape, colour) {
        ("rounded", "blue") => Some("model"),
        ("rounded", "gray") => Some("code"),
        ("rounded", "green") => Some("tool"),
        ("rounded", "orange") => Some("github"),
        ("rounded", "pink") => Some("person"),
        ("diamond", "blue") => Some("model_fork"),
        ("diamond", "gray") => Some("code_fork"),
        ("diamond", "pink") => Some("ask"),
        _ => None,
    }
}

/// A board read from its snapshot.
pub struct Board {
    elements: BTreeMap<String, Map<String, Value>>,
}

impl Board {
    /// The board a snapshot holds.
    pub fn from_snapshot(snapshot: &Value) -> Result<Board, String> {
        let elements = snapshot
            .get("elements")
            .and_then(Value::as_object)
            .ok_or("the snapshot holds no elements")?;
        let mut kept = BTreeMap::new();
        for (id, data) in elements {
            let data = data
                .as_object()
                .ok_or_else(|| format!("{id} is no object"))?;
            kept.insert(id.clone(), data.clone());
        }
        Ok(Board { elements: kept })
    }

    fn element(&self, id: &str) -> Option<Element<'_>> {
        self.elements
            .get_key_value(id)
            .map(|(id, data)| Element { id, data })
    }

    fn all(&self) -> impl Iterator<Item = Element<'_>> {
        self.elements.iter().map(|(id, data)| Element { id, data })
    }

    // @The legend and the headings left out of what the board records,TRACE_LIB_LEFT_OUT,trace,[],[DEC_BOARD_ELEMENTS_AS_NEEDS]
    /// What no need records: the legend's section and all inside it, a text in no section, which is
    /// a heading, and an arrow from or to either.
    fn left_out(&self) -> BTreeSet<String> {
        let legends: Vec<Area> = self
            .all()
            .filter(|element| element.kind() == "container" && element.field("text") == "Legend")
            .filter_map(|element| element.area())
            .collect();
        let mut out: BTreeSet<String> = self
            .all()
            .filter(|element| element.kind() != "arrow")
            .filter(|element| {
                element
                    .area()
                    .is_some_and(|area| legends.iter().any(|legend| legend.holds(area)))
            })
            .map(|element| element.id.to_owned())
            .collect();
        let sections: Vec<Area> = self
            .all()
            .filter(|element| element.kind() == "container" && !out.contains(element.id))
            .filter_map(|element| element.area())
            .collect();
        let headings: Vec<String> = self
            .all()
            .filter(|element| element.kind() == "text" && !out.contains(element.id))
            .filter(|element| {
                !element
                    .area()
                    .is_some_and(|area| sections.iter().any(|section| section.holds(area)))
            })
            .map(|element| element.id.to_owned())
            .collect();
        out.extend(headings);
        let arrows: Vec<String> = self
            .all()
            .filter(|element| element.kind() == "arrow")
            .filter(|element| {
                out.contains(element.field("from")) || out.contains(element.field("to"))
            })
            .map(|element| element.id.to_owned())
            .collect();
        out.extend(arrows);
        out
    }

    // @An element's section found as the smallest enclosing it,TRACE_LIB_SECTION,trace,[],[DEC_BOARD_ELEMENTS_AS_NEEDS]
    /// The smallest section holding an element whole, and each section whose edge it lies across.
    fn section(
        &self,
        element: &Element<'_>,
        out: &BTreeSet<String>,
    ) -> (Option<String>, Vec<String>) {
        let Some(area) = element.area() else {
            return (None, Vec::new());
        };
        let mut holding: Vec<(f64, &str)> = Vec::new();
        let mut across = Vec::new();
        for section in self.all() {
            if section.kind() != "container" || section.id == element.id || out.contains(section.id)
            {
                continue;
            }
            let Some(edge) = section.area() else { continue };
            if edge.holds(area) {
                holding.push((edge.w * edge.h, section.id));
            } else if edge.overlaps(area) && !area.holds(edge) {
                across.push(section.id.to_owned());
            }
        }
        holding.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
        (holding.first().map(|(_, id)| (*id).to_owned()), across)
    }
}

/// What the graph must say of one element, field by field and link by link.
fn expected(
    board: &Board,
    element: &Element<'_>,
    out: &BTreeSet<String>,
    said: &mut Vec<String>,
) -> Need {
    let id = element.id;
    let mut fields = BTreeMap::new();
    let mut links = BTreeMap::new();
    let (section, across) = board.section(element, out);
    for edge in across {
        said.push(format!("{id}: lies across the edge of the section {edge}"));
    }
    let kind = need_type(element.kind()).unwrap_or("");
    match element.kind() {
        "shape" => match step_kind(element.field("kind"), element.field("color")) {
            Some(step) => {
                fields.insert("step_kind", step.to_owned());
            }
            None => said.push(format!(
                "{id}: a {} {} block, of no kind the legend gives",
                element.field("color"),
                element.field("kind")
            )),
        },
        "container" => {
            let part = if element.field("color") == "blue" {
                "suggested_for_each"
            } else if ["For each ", "Each "]
                .iter()
                .any(|loop_title| element.field("text").starts_with(loop_title))
            {
                "for_each"
            } else if section.is_none() {
                "phase"
            } else {
                "group"
            };
            fields.insert("part_kind", part.to_owned());
        }
        "arrow" => {
            let colour = element.field("color");
            let label = element.field("label");
            let flow = if colour == ASKING {
                "asks"
            } else if !colour.is_empty() {
                said.push(format!(
                    "{id}: an arrow coloured {colour}, which the legend does not give"
                ));
                ""
            } else if element
                .data
                .get("dash")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                "from_back"
            } else if label.is_empty() {
                "orders"
            } else {
                "hands_on"
            };
            fields.insert("flow_kind", flow.to_owned());
            if !label.is_empty() {
                fields.insert("carries", label.to_owned());
            }
            links.insert("leaves", vec![element.field("from").to_owned()]);
            links.insert("enters", vec![element.field("to").to_owned()]);
        }
        _ => {}
    }
    if element.kind() != "arrow" {
        let text = element.field("text");
        fields.insert("title", title_of(text));
        fields.insert("content", tidy(text));
    }
    links.insert("within", section.into_iter().collect());
    Need {
        id: id.to_owned(),
        kind: kind.to_owned(),
        board: id.to_owned(),
        fields,
        links,
    }
}

// @A snapshot and the needs recording it compared both ways,TRACE_LIB_COMPARE,trace,[],[DEC_BOARD_ELEMENTS_AS_NEEDS, DEC_BOARD_CHECKED_BY_A_WORKSPACE_TOOL, NOTE_BOARD_CHECK_EXPECTED]
/// Each difference between a board's snapshot and the needs recording it, one sentence each in
/// order; none where every element has one need and every need one element, the two alike.
pub fn compare(snapshot: &Value, query: &Value) -> Result<Vec<String>, String> {
    let board = Board::from_snapshot(snapshot)?;
    let needs = needs_of(query)?;
    let out = board.left_out();
    let mut said = Vec::new();
    let mut by_element: BTreeMap<&str, Vec<&Need>> = BTreeMap::new();
    for need in &needs {
        if need.board.is_empty() {
            said.push(format!("{}: names no element of the board", need.id));
            continue;
        }
        match board.element(&need.board) {
            None => said.push(format!(
                "{}: names {}, which the board does not have",
                need.id, need.board
            )),
            Some(_) if out.contains(&need.board) => said.push(format!(
                "{}: names {}, which is the legend's or a heading",
                need.id, need.board
            )),
            Some(_) => by_element
                .entry(need.board.as_str())
                .or_default()
                .push(need),
        }
    }
    for element in board.all() {
        if out.contains(element.id) {
            continue;
        }
        let Some(recorded) = by_element.get(element.id) else {
            said.push(format!(
                "{}: no need records this {}",
                element.id,
                element.kind()
            ));
            continue;
        };
        if let [first, second, ..] = recorded.as_slice() {
            said.push(format!(
                "{}: recorded twice, by {} and {}",
                element.id, first.id, second.id
            ));
            continue;
        }
        let need = recorded[0];
        let wanted = expected(&board, &element, &out, &mut said);
        if need.kind != wanted.kind {
            said.push(format!(
                "{} {}: a {} on the board, a {} in the graph",
                element.id,
                need.id,
                element.kind(),
                need.kind
            ));
            continue;
        }
        let compared: &[&str] = match wanted.kind.as_str() {
            "step" => &["title", "content", "step_kind"],
            "part" => &["title", "content", "part_kind"],
            "flow" => &["flow_kind", "carries"],
            _ => &["title", "content"],
        };
        for &name in compared {
            let (board_value, graph_value) = (
                wanted.fields.get(name),
                need.fields.get(name).map(|value| tidy(value)),
            );
            if board_value.map(|value| tidy(value)) != graph_value {
                said.push(format!(
                    "{} {}: {name} on the board {:?}, in the graph {:?}",
                    element.id, need.id, board_value, graph_value
                ));
            }
        }
        for name in LINKS {
            let board_value = wanted.links.get(name).cloned().unwrap_or_default();
            let graph_value = need.links.get(name).cloned().unwrap_or_default();
            if board_value != graph_value {
                said.push(format!(
                    "{} {}: {name} on the board {board_value:?}, in the graph {graph_value:?}",
                    element.id, need.id
                ));
            }
        }
    }
    said.sort();
    said.dedup();
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// An export of a small board: a legend with a sample, a heading, a phase holding a blue loop,
    /// a model step, a fork in the loop, a text, an arrow handing on, one from back, one asking.
    const EXPORT: &str = r##"{"notice":"n","id":"e1","data":{"type":"container","text":"Legend","x":0,"y":-400,"w":500,"h":200},"version":1}
{"id":"e2","data":{"type":"shape","kind":"rounded","color":"blue","text":"**Model step**","x":10,"y":-380,"w":100,"h":50}}
{"id":"e3","data":{"type":"text","text":"The workflow, phase by phase","x":0,"y":-100,"size":"title"}}
{"id":"e10","data":{"type":"container","text":"1 · Understand","x":0,"y":0,"w":1000,"h":600}}
{"id":"e11","data":{"type":"container","color":"blue","text":"For each item","x":400,"y":20,"w":500,"h":300}}
{"id":"e12","data":{"type":"shape","kind":"rounded","color":"blue","text":"**understand**\nmodel: what is asked","x":20,"y":40,"w":200,"h":100}}
{"id":"e13","data":{"type":"shape","kind":"diamond","color":"blue","text":"**What matters?** (new)\nmodel: one item","x":420,"y":60,"w":200,"h":120}}
{"id":"e14","data":{"type":"text","text":"no: next","x":450,"y":250}}
{"id":"e15","data":{"type":"arrow","from":"e12","to":"e13","label":"each item"}}
{"id":"e16","data":{"type":"arrow","from":"e11","to":"e12","label":"new items it saw","dash":true}}
{"id":"e17","data":{"type":"arrow","from":"e13","to":"e12","label":"asking: why","dash":true,"color":"#e879a6"}}
{"id":"e18","data":{"type":"arrow","from":"e2","to":"e12"}}
"##;

    fn snapshot() -> Value {
        normalize(EXPORT).expect("the export normalizes")
    }

    fn need(id: &str, kind: &str, board: &str, extra: Value) -> Value {
        let mut need = json!({"id": id, "type": kind, "board": board, "within": [], "leaves": [], "enters": []});
        for (key, value) in extra.as_object().expect("an object") {
            need[key] = value.clone();
        }
        need
    }

    /// The needs recording the board above exactly.
    fn needs() -> Value {
        json!([
            need(
                "PART_PHASE",
                "part",
                "e10",
                json!({"title": "1 · Understand", "content": "1 · Understand", "part_kind": "phase"})
            ),
            need(
                "PART_LOOP",
                "part",
                "e11",
                json!({"title": "For each item", "content": "For each item", "part_kind": "suggested_for_each", "within": ["e10"]})
            ),
            need(
                "STEP_UNDERSTAND",
                "step",
                "e12",
                json!({"title": "understand", "content": "**understand**\nmodel: what is asked", "step_kind": "model", "within": ["e10"]})
            ),
            need(
                "STEP_WHAT",
                "step",
                "e13",
                json!({"title": "What matters?", "content": "**What matters?** (new)\nmodel: one item", "step_kind": "model_fork", "within": ["e11"]})
            ),
            need(
                "MARK_NEXT",
                "mark",
                "e14",
                json!({"title": "no: next", "content": "no: next", "within": ["e11"]})
            ),
            need(
                "FLOW_EACH",
                "flow",
                "e15",
                json!({"title": "understand to What matters?", "flow_kind": "hands_on", "carries": "each item", "leaves": ["e12"], "enters": ["e13"]})
            ),
            need(
                "FLOW_BACK",
                "flow",
                "e16",
                json!({"flow_kind": "from_back", "carries": "new items it saw", "leaves": ["e11"], "enters": ["e12"]})
            ),
            need(
                "FLOW_ASKS",
                "flow",
                "e17",
                json!({"flow_kind": "asks", "carries": "asking: why", "leaves": ["e13"], "enters": ["e12"]})
            ),
        ])
    }

    fn said(needs: &Value) -> Vec<String> {
        compare(&snapshot(), needs).expect("the inputs read")
    }

    /// The needs with the need `id` changed by `change`.
    fn changed(id: &str, change: impl Fn(&mut Value)) -> Value {
        let mut all = needs();
        for need in all.as_array_mut().expect("an array") {
            if need["id"] == id {
                change(need);
            }
        }
        all
    }

    fn one(said: &[String], part: &str) {
        assert!(
            said.iter().any(|line| line.contains(part)),
            "{part:?} not in {said:#?}"
        );
    }

    #[test]
    fn needs_recording_the_board_exactly_compare_clean() {
        assert_eq!(said(&needs()), Vec::<String>::new());
    }

    #[test]
    fn the_legend_its_arrows_and_the_headings_are_left_out() {
        let out = Board::from_snapshot(&snapshot())
            .expect("a board")
            .left_out();
        assert_eq!(
            out,
            ["e1", "e18", "e2", "e3"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        );
    }

    #[test]
    fn normalizing_keeps_only_what_is_compared_in_the_ids_order() {
        let reversed: Vec<&str> = EXPORT.lines().rev().collect();
        assert_eq!(
            normalize(&reversed.join("\n")).expect("it normalizes"),
            snapshot()
        );
        let first = &snapshot()["elements"]["e1"];
        assert!(
            first.get("text").is_some()
                && first.get("notice").is_none()
                && first.get("version").is_none()
        );
        assert!(snapshot()["elements"]["e3"].get("size").is_none());
    }

    #[test]
    fn an_export_missing_what_normalizing_needs_is_refused() {
        assert!(
            normalize("{\"data\":{\"type\":\"text\"}}")
                .expect_err("no id")
                .contains("no id")
        );
        assert!(
            normalize("{\"id\":\"e1\"}")
                .expect_err("no data")
                .contains("no data")
        );
        assert!(
            normalize("{\"id\":\"e1\",\"data\":{}}")
                .expect_err("no type")
                .contains("no type")
        );
        assert!(normalize("{\"id\":\"e1\",\"data\":{\"type\":\"text\"}}\n{\"id\":\"e1\",\"data\":{\"type\":\"text\"}}")
            .expect_err("twice")
            .contains("a second time"));
        assert!(
            normalize("not json")
                .expect_err("not JSON")
                .contains("not JSON")
        );
    }

    #[test]
    fn an_element_no_need_records_is_named() {
        let mut all = needs();
        all.as_array_mut()
            .expect("an array")
            .retain(|need| need["id"] != "FLOW_BACK");
        one(&said(&all), "e16: no need records this arrow");
    }

    #[test]
    fn a_need_naming_no_element_is_named() {
        let mut all = needs();
        all.as_array_mut()
            .expect("an array")
            .push(need("STEP_GONE", "step", "e99", json!({})));
        one(
            &said(&all),
            "STEP_GONE: names e99, which the board does not have",
        );
        let all = changed("STEP_WHAT", |need| need["board"] = json!(""));
        one(&said(&all), "STEP_WHAT: names no element of the board");
    }

    #[test]
    fn two_needs_for_one_element_are_named() {
        let mut all = needs();
        all.as_array_mut()
            .expect("an array")
            .push(need("MARK_AGAIN", "mark", "e14", json!({})));
        one(
            &said(&all),
            "e14: recorded twice, by MARK_NEXT and MARK_AGAIN",
        );
    }

    #[test]
    fn a_legend_sample_given_a_need_is_named() {
        let mut all = needs();
        all.as_array_mut()
            .expect("an array")
            .push(need("STEP_SAMPLE", "step", "e2", json!({})));
        one(
            &said(&all),
            "STEP_SAMPLE: names e2, which is the legend's or a heading",
        );
    }

    #[test]
    fn a_need_of_the_wrong_type_is_named() {
        let all = changed("MARK_NEXT", |need| need["type"] = json!("step"));
        one(
            &said(&all),
            "e14 MARK_NEXT: a text on the board, a step in the graph",
        );
    }

    #[test]
    fn a_kind_changed_is_named() {
        one(
            &said(&changed("STEP_WHAT", |need| {
                need["step_kind"] = json!("code_fork")
            })),
            "e13 STEP_WHAT: step_kind",
        );
        one(
            &said(&changed("PART_LOOP", |need| {
                need["part_kind"] = json!("for_each")
            })),
            "e11 PART_LOOP: part_kind",
        );
        one(
            &said(&changed("FLOW_BACK", |need| {
                need["flow_kind"] = json!("hands_on")
            })),
            "e16 FLOW_BACK: flow_kind",
        );
        one(
            &said(&changed("FLOW_ASKS", |need| {
                need["flow_kind"] = json!("from_back")
            })),
            "e17 FLOW_ASKS: flow_kind",
        );
    }

    #[test]
    fn a_title_or_text_changed_is_named() {
        one(
            &said(&changed("STEP_UNDERSTAND", |need| {
                need["title"] = json!("Understand")
            })),
            "e12 STEP_UNDERSTAND: title",
        );
        one(
            &said(&changed("STEP_UNDERSTAND", |need| {
                need["content"] = json!("**understand**\nmodel: what is wanted")
            })),
            "e12 STEP_UNDERSTAND: content",
        );
        one(
            &said(&changed("MARK_NEXT", |need| {
                need["content"] = json!("yes: next")
            })),
            "e14 MARK_NEXT: content",
        );
    }

    #[test]
    fn an_element_moved_into_another_section_is_named() {
        one(
            &said(&changed("STEP_WHAT", |need| {
                need["within"] = json!(["e10"])
            })),
            "e13 STEP_WHAT: within",
        );
        one(
            &said(&changed("PART_PHASE", |need| {
                need["within"] = json!(["e11"])
            })),
            "e10 PART_PHASE: within",
        );
    }

    #[test]
    fn an_arrow_moved_or_relabelled_is_named() {
        one(
            &said(&changed("FLOW_EACH", |need| {
                need["enters"] = json!(["e12"])
            })),
            "e15 FLOW_EACH: enters",
        );
        one(
            &said(&changed("FLOW_EACH", |need| {
                need["leaves"] = json!(["e13"])
            })),
            "e15 FLOW_EACH: leaves",
        );
        one(
            &said(&changed("FLOW_EACH", |need| {
                need["carries"] = json!("every item")
            })),
            "e15 FLOW_EACH: carries",
        );
    }

    #[test]
    fn a_board_changed_under_its_needs_is_named() {
        let mut board = snapshot();
        board["elements"]["e13"]["color"] = json!("gray");
        one(
            &compare(&board, &needs()).expect("it reads"),
            "e13 STEP_WHAT: step_kind",
        );
        let mut board = snapshot();
        board["elements"]["e15"]["dash"] = json!(true);
        one(
            &compare(&board, &needs()).expect("it reads"),
            "e15 FLOW_EACH: flow_kind",
        );
        let mut board = snapshot();
        board["elements"]["e13"]["x"] = json!(350);
        let said = compare(&board, &needs()).expect("it reads");
        one(&said, "e13: lies across the edge of the section e11");
        one(&said, "e13 STEP_WHAT: within");
    }

    #[test]
    fn a_section_titled_for_each_or_each_is_a_loop_and_any_other_a_group() {
        let board = normalize(
            r##"{"id":"e1","data":{"type":"container","text":"3 · Build","x":0,"y":0,"w":900,"h":900}}
{"id":"e2","data":{"type":"container","text":"Each failed test (new)","x":10,"y":10,"w":200,"h":200}}
{"id":"e3","data":{"type":"container","text":"Tests: four kinds","x":300,"y":10,"w":200,"h":200}}
{"id":"e4","data":{"type":"container","text":"For each case","x":600,"y":10,"w":200,"h":200}}
{"id":"e5","data":{"type":"container","text":"For each attempt","x":2000,"y":0,"w":200,"h":200}}"##,
        )
        .expect("it normalizes");
        let part = |id: &str, board: &str, title: &str, text: &str, kind: &str, within: Value| {
            need(
                id,
                "part",
                board,
                json!({"title": title, "content": text, "part_kind": kind, "within": within}),
            )
        };
        let needs = |failed: &str| {
            json!([
                part(
                    "PART_BUILD",
                    "e1",
                    "3 · Build",
                    "3 · Build",
                    "phase",
                    json!([])
                ),
                part(
                    "PART_FAILED",
                    "e2",
                    "Each failed test",
                    "Each failed test (new)",
                    failed,
                    json!(["e1"])
                ),
                part(
                    "PART_TESTS",
                    "e3",
                    "Tests: four kinds",
                    "Tests: four kinds",
                    "group",
                    json!(["e1"])
                ),
                part(
                    "PART_CASE",
                    "e4",
                    "For each case",
                    "For each case",
                    "for_each",
                    json!(["e1"])
                ),
                part(
                    "PART_ATTEMPT",
                    "e5",
                    "For each attempt",
                    "For each attempt",
                    "for_each",
                    json!([])
                ),
            ])
        };
        assert_eq!(
            compare(&board, &needs("for_each")).expect("it reads"),
            Vec::<String>::new()
        );
        one(
            &compare(&board, &needs("group")).expect("it reads"),
            "e2 PART_FAILED: part_kind",
        );
    }

    #[test]
    fn a_block_or_arrow_of_no_kind_the_legend_gives_is_named() {
        let mut board = snapshot();
        board["elements"]["e12"]["color"] = json!("purple");
        one(
            &compare(&board, &needs()).expect("it reads"),
            "e12: a purple rounded block, of no kind the legend gives",
        );
        let mut board = snapshot();
        board["elements"]["e15"]["color"] = json!("#000000");
        one(
            &compare(&board, &needs()).expect("it reads"),
            "e15: an arrow coloured #000000",
        );
    }
}
