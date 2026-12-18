# WebSockets and streaming

## Explicit WebSocket close frames

In Axum 0.8.0, the inherent `WebSocket::close` method was removed. Send a
close frame with `socket.send(Message::Close(None)).await?`, or pass a
`CloseFrame` with a code and reason in `Some`.

## HTTP/1 and HTTP/2 upgrades

In Axum 0.8.0, register a `WebSocketUpgrade` handler with
`.route("/ws", axum::routing::any(ws_endpoint))` to accept HTTP/1.1 GET
upgrades and HTTP/2 extended CONNECT on the same path.

## Stream termination

From Axum 0.8.5, `WebSocket` implements `FusedStream`. Use `is_terminated()`
to check whether the stream has ended in a loop that polls several streams.

## Dynamic subprotocol selection

From Axum 0.8.9, inspect the client's offers with
`WebSocketUpgrade::requested_protocols()` and select one with
`set_selected_protocol` before calling `on_upgrade`.

## SSE data and feature availability

From Axum 0.8.5, the server can write arbitrary bytes into SSE data fields,
including bytes that cannot be represented in a Rust string.

From Axum 0.8.5, disabling Axum's `tokio` feature leaves the `sse` module
and `Sse` type available.

## Streaming JSON body limits

Starting in axum-extra 0.12.5, `JsonLines` enforces Axum's default request
body limit. Configure `DefaultBodyLimit` for routes that accept larger
newline-delimited JSON streams.
