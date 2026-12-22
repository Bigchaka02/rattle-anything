# Does Reqwest reject the same HTTP statuses as Axios?

[The Pro example](https://rustanything.ai/pro#lookup) pairs a saved package lookup with a separate test anyone can run locally. No license key or external HTTP service is needed for the test.

## Reproduce the numbers

From this directory, use stable Rust and Node.js 24 with npm. Dependency installation needs network access on a cold cache.

```sh
npm ci --ignore-scripts
node check.mjs
```

The [Node runner](check.mjs) starts a temporary loopback HTTP server. Axios and the [Rust client](src/main.rs) each make one request per status. Both bypass environment proxies and have timeouts. A transport failure, a wrong status, unexpected requests or a change from the [published result](../../website/content/pro-http.json) fails the check. Each Rust decision uses the same response.

| Client decision | Matches with Axios | Where it differs |
| --- | ---: | --- |
| Accept a successful `send()` | 2/7 | 302, 304, 404, 429, 500 |
| Add `error_for_status()` | 5/7 | 302, 304 |
| Check `status().is_success()` | 7/7 | None in this sample |

The seven responses are 200, 204, 302, 304, 404, 429 and 500. There is no `Location` header on the 302, so the clients evaluate the status directly. Axios used its default [status handling](https://axios-http.com/docs/handling_errors). Reqwest's [error_for_status](https://docs.rs/reqwest/0.13.5/reqwest/blocking/struct.Response.html#method.error_for_status) handles 4xx and 5xx. For a caller that accepts only 2xx, explicitly check `is_success()` and decide how to represent the other responses.

This compares success and error decisions on these particular statuses. It does not test following redirects, response parsing, error types, retries or custom Axios settings. The sample provides no estimate of production traffic or time saved.

## Inspect the Pro result

The [saved JSON](../../website/content/pro-lookup.json) contains the tool name, arguments and structured result from a local run of the Pro MCP server on 18 December 2026 with a test account. The status difference is marked `verified` and links to this check. The JSON note is marked unverified, because no recorded check covers it yet. Earlier versions of the lookup suggested `error_for_status()` alone; this check showed it still accepts 302 and 304.

To compare the current hosted result with the snapshot, use a [configured Pro client](https://rustanything.ai/pro/setup) and ask it to call `crate_lookup` with `{"ecosystem":"npm","package":"axios"}`. Check the returned `structuredContent`. The hosted catalog can change independently of these client versions. The free check never calls the Pro server.

Maintainers can refresh the client results with `node check.mjs --update` after reviewing a dependency change. Inspect the JSON diff and rerun without the flag before publishing. Updating this file does not refresh the lookup.
