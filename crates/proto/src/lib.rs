//! `orkestar-proto` (L0): the types every Orkestar crate and process agrees on.
//!
//! Agent kinds, permission modes, task states, agent events, ArtCraft app identifiers and the
//! messages exchanged between `ork`, the desktop app and `ork daemon` over the local socket.
//! Plain data only (serde), no I/O, so the thin UI can depend on it.
