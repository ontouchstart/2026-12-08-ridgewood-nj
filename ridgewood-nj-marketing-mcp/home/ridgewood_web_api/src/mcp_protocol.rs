use axum::Json;
use crate::mcp_tools;

pub async fn handle_mcp_message(
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {
    println!("DEBUG: Received raw MCP payload: {}", payload);
    
    let method = payload["method"].as_str().ok_or((axum::http::StatusCode::BAD_REQUEST, "Missing method".to_string()))?;
    let id = payload["id"].clone();
    
    println!("DEBUG: Processing method: {} (ID: {:?})", method, id);

    match method {
        "initialize" => {
            let response = serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "ridgewood-marketing-api",
                        "version": "1.0.0"
                    }
                }
            });
            println!("DEBUG: Sending initialize response");
            Ok(Json(response))
        }
        "tools/call" => {
            let name = payload["params"]["name"].as_str().ok_or((axum::http::StatusCode::BAD_REQUEST, "Missing tool name".to_string()))?;
            let args = payload["params"]["arguments"].clone();
            
            println!("DEBUG: Calling tool: {} with args: {}", name, args);
            
            match mcp_tools::handle_tool_call(name, args).await {
                Ok(result) => {
                    println!("DEBUG: Tool success: {}", result);
                    Ok(Json(serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": result
                    })))
                },
                Err(e) => {
                    println!("DEBUG: Tool error: {}", e);
                    Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, e))
                },
            }
        }
        _ => {
            println!("DEBUG: Unsupported method received: {}", method);
            Err((axum::http::StatusCode::BAD_REQUEST, format!("Method {} not supported", method)))
        }
    }
}
