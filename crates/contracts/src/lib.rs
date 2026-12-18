//! The wire contract between the ReqHealth API and its clients (the Leptos panel, the CLI, CI).
//!
//! One module per resource (`projects`, `checks`, `runs`, `events`), each holding its request and
//! response types. The API maps its records to these types; the web client deserializes them. A
//! breaking change here is a breaking change of `/api/v1`.
