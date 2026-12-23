//! Preserve CPython's three nonfinite JSON constants at the HTTP boundary.
//! All other syntax is validated by serde_json before values are restored.
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const NAN_SENTINEL: &str = "1.1e+999900";
pub const POS_INF_SENTINEL: &str = "1.2e+999900";
pub const NEG_INF_SENTINEL: &str = "-1.2e+999900";

pub fn canonical_token(raw: &str) -> &str {
    match raw {
        NAN_SENTINEL => "NaN",
        POS_INF_SENTINEL => "Infinity",
        NEG_INF_SENTINEL => "-Infinity",
        other => other,
    }
}

pub fn nonfinite_label(number: &serde_json::Number) -> Option<&'static str> {
    match number.as_str() {
        NAN_SENTINEL | "NaN" => Some("NaN"),
        POS_INF_SENTINEL | "Infinity" => Some("Infinity"),
        NEG_INF_SENTINEL | "-Infinity" => Some("-Infinity"),
        _ => None,
    }
}

pub fn number_from_token(token: &str) -> serde_json::Number {
    let normalized = match token {
        "NaN" => NAN_SENTINEL,
        "Infinity" => POS_INF_SENTINEL,
        "-Infinity" => NEG_INF_SENTINEL,
        other => other,
    };
    normalized
        .parse::<serde_json::Number>()
        .expect("valid JSON number")
}

pub fn number_value(token: &str) -> Value {
    Value::Number(number_from_token(token))
}

fn strings(value: &Value, seen: &mut HashSet<String>) {
    match value {
        Value::String(value) => {
            seen.insert(value.clone());
        }
        Value::Array(values) => {
            for value in values {
                strings(value, seen);
            }
        }
        Value::Object(object) => {
            for (key, value) in object {
                seen.insert(key.clone());
                strings(value, seen);
            }
        }
        _ => {}
    }
}
fn restore(value: &mut Value, markers: &HashMap<String, &str>) {
    match value {
        Value::String(text) => {
            if let Some(number) = markers.get(text) {
                *value = Value::Number(number_from_token(number));
            }
        }
        Value::Array(values) => {
            for value in values {
                restore(value, markers);
            }
        }
        Value::Object(object) => {
            for value in object.values_mut() {
                restore(value, markers);
            }
        }
        _ => {}
    }
}
/// Accept exactly NaN, Infinity and -Infinity as the reference JSON decoder does.
/// Marker selection includes decoded keys and strings, including Unicode escapes.
pub fn parse(text: &str) -> Result<Value, serde_json::Error> {
    let strict_error = match serde_json::from_str(text) {
        Ok(value) => return Ok(value),
        Err(error) => error,
    };
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut index = 0;
    let mut quoted = false;
    while index < bytes.len() {
        if quoted {
            match bytes[index] {
                b'\\' => {
                    index = (index + 2).min(bytes.len());
                    continue;
                }
                b'"' => quoted = false,
                _ => {}
            }
            index += 1;
            continue;
        }
        if bytes[index] == b'"' {
            quoted = true;
            index += 1;
            continue;
        }
        let tail = &bytes[index..];
        let constant = ["-Infinity", "Infinity", "NaN"]
            .into_iter()
            .find(|constant| tail.starts_with(constant.as_bytes()));
        if let Some(constant) = constant {
            spans.push((index, index + constant.len(), constant));
            index += constant.len();
        } else {
            index += 1;
        }
    }
    if spans.is_empty() {
        return Err(strict_error);
    }
    let replace = |values: &[String]| {
        let mut rewritten = String::with_capacity(text.len());
        let mut previous = 0;
        for ((start, end, _), value) in spans.iter().zip(values) {
            rewritten.push_str(&text[previous..*start]);
            rewritten.push_str(value);
            previous = *end;
        }
        rewritten.push_str(&text[previous..]);
        rewritten
    };
    let masked = replace(&vec!["null".to_owned(); spans.len()]);
    let first = match serde_json::from_str::<Value>(&masked) {
        Ok(value) => value,
        Err(_) => return Err(strict_error),
    };
    let mut seen = HashSet::new();
    strings(&first, &mut seen);
    let mut markers = HashMap::new();
    let mut replacements = Vec::new();
    let mut nonce = 0u64;
    for (_, _, constant) in &spans {
        let marker = loop {
            let marker = format!("__numera_nonfinite_{nonce}__");
            nonce += 1;
            if seen.insert(marker.clone()) {
                break marker;
            }
        };
        replacements.push(serde_json::to_string(&marker)?);
        markers.insert(marker, *constant);
    }
    let mut value = serde_json::from_str(&replace(&replacements))?;
    restore(&mut value, &markers);
    Ok(value)
}
