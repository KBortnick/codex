# MCP Slash Command Integration

This note documents how to wire a new slash command that directly invokes an MCP tool
and optionally writes the result into the composer.

## Overview

The flow is:
1) Define a new slash command in the TUI.
2) Dispatch it from the chat widget to `Op::CallMcpTool`.
3) Handle `Op::CallMcpTool` in core and invoke the tool.
4) When the MCP tool returns, parse the result and update UI state (optional).

## 1) Add a slash command

Update `tui/src/slash_command.rs`:
- Add a new enum variant.
- Add a description.
- Mark it available during task if desired.

## 2) Dispatch the command

In `tui/src/chatwidget.rs`, add a `SlashCommand::<YourCmd>` match arm in
`dispatch_command` that:
- Generates a unique `call_id`
- Sets any local UI state you want to track (e.g., `pending_voice_input_call_id`)
- Calls `submit_op(Op::CallMcpTool { ... })`

Example (voice listen):
```
let call_id = format!("voice-{}", rand::random::<u64>());
self.pending_voice_input = Some(PendingVoiceInput {
    call_id: call_id.clone(),
    no_compose: false,
});
let args = json!({
    "message": "Listening",
    "wait_for_response": true,
    "listen_duration_min": 2,
    "listen_duration_max": 60
});
self.submit_op(Op::CallMcpTool {
    call_id,
    server: "voicemode".to_string(),
    tool: "converse".to_string(),
    arguments: Some(args),
});
```

## 3) Wire the Op in core

Add a new variant in `protocol/src/protocol.rs`:
```
CallMcpTool { call_id, server, tool, arguments }
```

Handle it in `core/src/codex.rs` by calling:
```
crate::mcp_tool_call::handle_mcp_tool_call(...)
```

That helper automatically emits `McpToolCallBegin` and `McpToolCallEnd` events
so the UI can show progress and results.

## 4) Consume the result (optional)

If you want to insert MCP output into the composer, you can:
- Track the `call_id` when you dispatch.
- In `handle_mcp_end_now`, detect that `call_id`.
- Parse `CallToolResult.structured_content` or text content and update the composer.

Voice transcript extraction lives in:
- `tui/src/chatwidget.rs::extract_voice_transcript`

## Notes

- MCP results are rendered in the history automatically; composer insertion is optional.
- If the MCP tool returns JSON in `structuredContent`, prefer that over text.
- Keep message strings short; the tool call itself appears in history output.
- If you want `/listen` to auto-submit without touching the composer, parse
  `--no-compose` and send the transcript straight as a user message.
- Support `--min`/`--max` options to tune the listen duration (seconds).
