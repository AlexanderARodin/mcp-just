//! Tool definitions (`tools/list`) and execution (`tools/call`).

use serde_json::{Value, json};

use super::config::Config;
use super::rpc::code;

/// JSON-RPC error for a bad request: (error code, message).
/// Codes come from `rpc::code`.
type CallError = (i64, String);

//  //  //  //  //  //  //  //
/// Expose each recipe as an MCP tool with the pass-through schema:
/// one optional `args` property — an array of strings handed verbatim to
/// `just`, which validates arity and applies defaults.
pub fn definitions(recipes: &[just_runner::Recipe]) -> Vec<Value> {
    recipes
        .iter()
        .map(|r| {
            json!({
                "name": r.name,
                "description": r.description,
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "args": {
                            "type": "array",
                            "items": { "type": "string" }
                        }
                    },
                    "required": [],
                }
            })
        })
        .collect()
}

/// Run the named recipe and wrap its output as an MCP tool result.
/// Stateless: lists the justfile's recipes here and uses that listing to
/// whitelist the name (also blocking attempts to smuggle flags into `just`).
/// A broken justfile is a request error (-32603), not a tool result.
/// Returns Err((code, message)) only for request errors; recipe failures
/// are normal tool results with `isError: true`.
pub fn call(req: &Value, cfg: &Config) -> Result<Value, CallError> {
    let params = req.get("params").unwrap_or(&Value::Null);
    let name = params
        .get("name")
        .and_then(|n| n.as_str())
        .ok_or((code::INVALID_PARAMS, "missing tool name".to_string()))?;

    // No justfile attached: the whitelist is empty, same as an unknown recipe.
    let Some(path) = cfg.justfile.as_deref() else {
        return Err((code::INVALID_PARAMS, format!("unknown tool: {name}")));
    };

    // fresh listing doubles as the whitelist; running uses the found recipe's
    // own name, so nothing unlisted can reach `just`
    let recipes = just_runner::recipes(path).map_err(|e| (code::INTERNAL_ERROR, e.to_string()))?;
    let recipe = recipes
        .iter()
        .find(|r| r.name == name)
        .ok_or((code::INVALID_PARAMS, format!("unknown tool: {name}")))?;

    let arguments = params.get("arguments").unwrap_or(&Value::Null);
    let args = collect_args(arguments)?;
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();

    log::debug!("call tool: {} {:?}", recipe.name, args);
    let out = just_runner::run(
        path,
        Some(cfg.working_directory.as_path()),
        &recipe.name,
        &arg_refs,
    )
    .map_err(|e| (code::INTERNAL_ERROR, e.to_string()))?;

    Ok(json!({
        "content": [{ "type": "text", "text": out.text() }],
        "isError": out.is_error,
    }))
}

/// Extract positional values from MCP `arguments`: an optional `args` array
/// of strings, passed verbatim to `just` (which validates arity/defaults).
fn collect_args(arguments: &Value) -> Result<Vec<String>, CallError> {
    let provided = match arguments {
        Value::Object(map) => map,
        Value::Null => &serde_json::Map::new(),
        _ => {
            return Err((
                code::INVALID_PARAMS,
                "arguments must be an object".to_string(),
            ));
        }
    };

    // reject unknown keys so typos/host bugs don't silently do nothing
    for key in provided.keys() {
        if key != "args" {
            return Err((code::INVALID_PARAMS, format!("unknown argument: {key}")));
        }
    }

    let Some(value) = provided.get("args") else {
        return Ok(Vec::new());
    };
    let values = value.as_array().ok_or((
        code::INVALID_PARAMS,
        "argument `args` must be an array of strings".to_string(),
    ))?;
    values
        .iter()
        .map(|v| {
            v.as_str().map(str::to_string).ok_or((
                code::INVALID_PARAMS,
                "argument `args` must be an array of strings".to_string(),
            ))
        })
        .collect()
}

//  //  //  //  //  //  //  //
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_args_validates_array() {
        assert_eq!(
            collect_args(&json!({ "args": ["a", "b c"] })).unwrap(),
            ["a", "b c"]
        );
        assert_eq!(collect_args(&json!({})).unwrap(), Vec::<String>::new());
        assert_eq!(collect_args(&Value::Null).unwrap(), Vec::<String>::new());
        assert_eq!(
            collect_args(&json!([1])).unwrap_err().0,
            code::INVALID_PARAMS
        );
        assert_eq!(
            collect_args(&json!({ "args": "not-an-array" }))
                .unwrap_err()
                .0,
            code::INVALID_PARAMS
        );
        assert_eq!(
            collect_args(&json!({ "args": [42] })).unwrap_err().0,
            code::INVALID_PARAMS
        );
        assert_eq!(
            collect_args(&json!({ "bogus": [] })).unwrap_err().0,
            code::INVALID_PARAMS
        );
    }
}
