//! `craftcrew-mcp` (L1): the Model Context Protocol over stdio, hand-written JSON-RPC 2.0 after
//! `vectorcraft/crates/mcp/src/server.rs`.
//!
//! - [`Server`] answers `initialize`, `ping`, `tools/list` and `tools/call` (and the
//!   notifications) for a [`Tools`] implementation; one JSON message per line, no panics on any
//!   input.
//! - [`StdioClient`] starts an MCP server as a process and talks to it; [`McpProcess`] keeps one
//!   running across calls and starts it again after a crash (the official `<app>-cli mcp`).

mod client;
mod server;

pub use client::{CallOptions, McpError, McpProcess, Progress, ServerSpec, StdioClient};
pub use server::{
    INTERNAL_ERROR, INVALID_PARAMS, INVALID_REQUEST, METHOD_NOT_FOUND, MODERN_VERSION, PARSE_ERROR, PROTOCOL_VERSION, SUPPORTED_VERSIONS, Server,
    ToolResult, Tools,
};
