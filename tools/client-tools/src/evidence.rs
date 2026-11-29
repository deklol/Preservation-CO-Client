use crate::Result;
use serde_json::Value;
use std::{ffi::OsString, fs};

fn validate(value: &Value) -> Result<()> {
    let object = value
        .as_object()
        .ok_or("REA output must be a JSON object")?;
    if object.get("error").is_some_and(|value| !value.is_null())
        || object.contains_key("code")
        || object.get("ok") == Some(&Value::Bool(false))
    {
        return Err("REA reported an analysis error; inspect the saved evidence file".into());
    }
    if !object.get("evidence_id").is_some_and(Value::is_string)
        || !object.contains_key("normalized_result")
    {
        return Err("REA returned no canonical evidence record".into());
    }
    Ok(())
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 1 {
        return Err("usage: client-tools validate-evidence <file.json>".into());
    }
    let value = serde_json::from_reader(fs::File::open(&args[0])?)?;
    validate(&value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn error_json_is_not_success_even_if_the_process_exited_zero() {
        for value in [
            json!({"error":"Analysis failed"}),
            json!({"code":"invalid_request"}),
            json!({"ok":false}),
            json!([]),
        ] {
            assert!(validate(&value).is_err());
        }
        assert!(validate(&json!({"evidence_id":"ev_example","normalized_result":{}})).is_ok());
    }
}
