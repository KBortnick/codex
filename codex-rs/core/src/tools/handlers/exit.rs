use crate::function_tool::FunctionCallError;
use crate::tools::context::ToolInvocation;
use crate::tools::context::ToolOutput;
use crate::tools::context::ToolPayload;
use crate::tools::registry::ToolHandler;
use crate::tools::registry::ToolKind;
use async_trait::async_trait;
use serde::Deserialize;

#[derive(Deserialize)]
struct ExitArgs {
    #[serde(default)]
    mode: Option<String>,
}

pub struct ExitHandler;

#[async_trait]
impl ToolHandler for ExitHandler {
    fn kind(&self) -> ToolKind {
        ToolKind::Function
    }

    async fn is_mutating(&self, _invocation: &ToolInvocation) -> bool {
        true
    }

    async fn handle(&self, invocation: ToolInvocation) -> Result<ToolOutput, FunctionCallError> {
        let ToolInvocation { session, payload, .. } = invocation;

        let args = match payload {
            ToolPayload::Function { arguments } => parse_exit_args(&arguments)?,
            _ => {
                return Err(FunctionCallError::RespondToModel(
                    "exit_codex handler received unsupported payload".to_string(),
                ));
            }
        };

        if let Some(mode) = args.mode {
            if mode != "shutdown" {
                return Err(FunctionCallError::RespondToModel(format!(
                    "unsupported exit mode: {mode} (use \"shutdown\")"
                )));
            }
        }

        session
            .services
            .agent_control
            .shutdown_agent(session.conversation_id)
            .await
            .map_err(|err| {
                FunctionCallError::RespondToModel(format!(
                    "failed to request shutdown: {err}"
                ))
            })?;

        Ok(ToolOutput::Function {
            content: "Shutdown requested.".to_string(),
            content_items: None,
            success: Some(true),
        })
    }
}

fn parse_exit_args(arguments: &str) -> Result<ExitArgs, FunctionCallError> {
    if arguments.trim().is_empty() {
        return Ok(ExitArgs { mode: None });
    }
    serde_json::from_str::<ExitArgs>(arguments).map_err(|err| {
        FunctionCallError::RespondToModel(format!("failed to parse function arguments: {err}"))
    })
}
