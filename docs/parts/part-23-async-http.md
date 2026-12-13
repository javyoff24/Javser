# Part 23 — Source-level Async HTTP

Part 23 connects the Part 22 HTTP client to Javser source programs. HTTP calls are available as namespaced built-ins and can be called from an `async fn`. The async function is scheduled on Javser's Tokio blocking-worker pool, so multiple independent requests can run concurrently; `await` retrieves each completed result.

## Example

```javser
import http

async fn fetch(url: string) -> object {
    return http.get(url)
}

async fn main() -> int {
    let task: Task<object> = fetch("https://example.com")
    let response: object = await task

    output(http.status(response))
    output(http.body(response))
    output(http.header(response, "content-type"))
    return 0
}
```

## HTTP functions

- `http.get(url)` — GET request.
- `http.post_json(url, json_text)` — POST JSON text.
- `http.request(method, url, body?)` — GET, POST, PUT, PATCH, DELETE, HEAD, or OPTIONS.
- `http.status(response)` — integer HTTP status.
- `http.body(response)` — response body as text.
- `http.json(response)` — parsed JSON value; raises an error if the body is not valid JSON.
- `http.header(response, name)` — response header value, or null when absent.

Request functions return an object with `status`, `ok`, `body`, `content_type`, `headers`, and `json` fields. Because source-level object member/index expressions are not implemented yet, use the response accessor functions above.

## Execution and safety

Run the example with `cargo run --example part23_async_http`. It starts a local HTTP fixture, then executes the actual `.jvs` source so CI does not depend on public internet availability.

HTTP requests use the Part 22 client's 15-second timeout, redirect limit, HTTP/HTTPS URL validation, and 8 MiB response limit. Requests currently use a blocking HTTP transport inside the async worker pool: tasks can execute concurrently, but this is not a fully non-blocking socket implementation. Do not send secrets to untrusted hosts or use arbitrary user-provided URLs in privileged backend services without an application-specific network policy.
