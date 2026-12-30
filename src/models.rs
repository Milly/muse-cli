//! `muse models` — the model catalogue the app's picker is built from.
//!
//! `/model` answers which model the VM is currently running. `api/models/list`
//! is a different thing: the list of models an account may switch to. The
//! response shape is not part of any published contract, so the renderer
//! accepts the plausible shapes and falls back to the raw JSON rather than
//! inventing an error when a field is missing.

use serde_json::Value;

/// Keys that may hold the array of models, in the order worth trying.
const LIST_KEYS: [&str; 5] = [
    "models",
    "available_models",
    "availableModels",
    "data",
    "items",
];

/// The model array inside whatever envelope the server sent.
pub fn entries(value: &Value) -> Option<&Vec<Value>> {
    if let Some(array) = value.as_array() {
        return Some(array);
    }
    let object = value.as_object()?;
    for key in LIST_KEYS {
        if let Some(array) = object.get(key).and_then(Value::as_array) {
            return Some(array);
        }
    }
    // A single unknown envelope key is still better than nothing: use the first
    // array of objects, which is where a list of records usually lives.
    object.values().find_map(|inner| {
        inner
            .as_array()
            .filter(|array| array.iter().any(Value::is_object) || array.is_empty())
    })
}

fn first_string<'a>(entry: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| entry.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

fn first_number(entry: &Value, keys: &[&str]) -> Option<i64> {
    keys.iter()
        .find_map(|key| entry.get(*key).and_then(Value::as_i64))
}

fn model_id(entry: &Value) -> Option<&str> {
    first_string(entry, &["model_id", "id", "name", "slug", "model"])
}

fn display_name(entry: &Value) -> Option<&str> {
    first_string(entry, &["display_name", "displayName", "title", "name"])
}

fn provider(entry: &Value) -> Option<&str> {
    first_string(
        entry,
        &["provider", "provider_id", "providerId", "family", "tier"],
    )
}

fn context_window(entry: &Value) -> Option<i64> {
    first_number(
        entry,
        &[
            "context_window",
            "contextWindow",
            "context_window_tokens",
            "max_context_window",
            "maxContextWindow",
        ],
    )
}

/// One line per model, columns padded to the widest value.
///
/// Every column is optional: a model that only carries an id still prints, and
/// nothing is dropped because a sibling field is missing.
pub fn render_table(value: &Value) -> String {
    let Some(models) = entries(value) else {
        // No array: this is not a list. Show what came back instead of
        // pretending it is empty.
        return crate::cli::render(value);
    };
    if models.is_empty() {
        return "no models".to_string();
    }

    let rows: Vec<(String, String, String, String)> = models
        .iter()
        .filter_map(|entry| {
            let id = model_id(entry)?.to_string();
            let display = display_name(entry).unwrap_or("-").to_string();
            let provider = provider(entry).unwrap_or("-").to_string();
            let context = match context_window(entry) {
                Some(tokens) => tokens.to_string(),
                None => "-".to_string(),
            };
            Some((id, display, provider, context))
        })
        .collect();

    if rows.is_empty() {
        // Objects without any id we recognise: the raw JSON is the honest view.
        return crate::cli::render(value);
    }

    let w_id = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(2);
    let w_display = rows.iter().map(|r| r.1.chars().count()).max().unwrap_or(7);
    let w_provider = rows.iter().map(|r| r.2.chars().count()).max().unwrap_or(8);
    let w_context = rows.iter().map(|r| r.3.chars().count()).max().unwrap_or(7);

    let mut out = format!(
        "{:<w_id$}  {:<w_display$}  {:<w_provider$}  {:<w_context$}\n",
        "id", "display", "provider", "context",
    );
    for (id, display, provider, context) in &rows {
        out.push_str(&format!(
            "{id:<w_id$}  {display:<w_display$}  {provider:<w_provider$}  {context:<w_context$}\n",
        ));
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_a_models_envelope() {
        let value = json!({ "models": [
            { "model_id": "auto/auto", "display_name": "Auto", "provider": "auto" },
            { "model_id": "openai/gpt", "display_name": "GPT", "provider": "openai", "context_window": 128000 }
        ]});
        let table = render_table(&value);
        assert!(table.contains("auto/auto"), "{table}");
        assert!(table.contains("128000"), "{table}");
        assert_eq!(table.lines().count(), 3, "{table}");
    }

    #[test]
    fn reads_a_bare_array_with_alternative_keys() {
        let value = json!([
            { "id": "a", "name": "Alpha", "tier": "official" },
            { "id": "b", "displayName": "Beta", "providerId": "p", "contextWindow": 4096 }
        ]);
        let table = render_table(&value);
        assert!(table.contains("Alpha"), "{table}");
        assert!(table.contains("4096"), "{table}");
    }

    #[test]
    fn an_empty_list_says_so() {
        assert_eq!(render_table(&json!({ "models": [] })), "no models");
    }

    #[test]
    fn an_object_without_records_falls_back_to_json() {
        let value = json!({ "ok": true, "note": "nothing" });
        let rendered = render_table(&value);
        assert!(rendered.contains("\"ok\""), "{rendered}");
    }

    #[test]
    fn entries_survives_an_unknown_envelope_key() {
        let value = json!({ "catalog": [ { "id": "x" } ] });
        let list = entries(&value).expect("list");
        assert_eq!(list.len(), 1);
    }
}
