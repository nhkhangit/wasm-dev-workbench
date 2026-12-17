use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct JsonKeyDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<String>,
}

fn sort_value(val: &Value) -> Value {
    match val {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> = map
                .iter()
                .map(|(k, v)| (k.clone(), sort_value(v)))
                .collect();
            let mut out = Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(sort_value).collect()),
        other => other.clone(),
    }
}

/// Formats JSON with deterministically sorted object keys for clean diffs.
pub fn canonicalize_json(raw: &str) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(raw).map_err(|e| format!("invalid JSON: {e}"))?;
    let sorted = sort_value(&parsed);
    serde_json::to_string_pretty(&sorted).map_err(|e| format!("serialization failed: {e}"))
}

/// Compares top-level keys of two JSON objects locally.
pub fn diff_json_keys(left_raw: &str, right_raw: &str) -> Result<JsonKeyDiff, String> {
    let left: Value =
        serde_json::from_str(left_raw).map_err(|e| format!("invalid left JSON: {e}"))?;
    let right: Value =
        serde_json::from_str(right_raw).map_err(|e| format!("invalid right JSON: {e}"))?;

    let left_obj = left
        .as_object()
        .ok_or_else(|| "left JSON must be an object".to_string())?;
    let right_obj = right
        .as_object()
        .ok_or_else(|| "right JSON must be an object".to_string())?;

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();

    for (k, v) in left_obj {
        match right_obj.get(k) {
            None => removed.push(k.clone()),
            Some(rv) if sort_value(v) != sort_value(rv) => changed.push(k.clone()),
            Some(_) => {}
        }
    }
    for k in right_obj.keys() {
        if !left_obj.contains_key(k) {
            added.push(k.clone());
        }
    }

    added.sort();
    removed.sort();
    changed.sort();

    Ok(JsonKeyDiff {
        added,
        removed,
        changed,
    })
}
