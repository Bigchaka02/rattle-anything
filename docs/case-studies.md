# Case studies

How other teams moved code to Rust, and what Rust Anything checked along the way. Back to the [README](../README.md).

## Three-rs

[![Three.js and three-rs lighting before and after correcting the orbit speed](examples/three-rs/lights.gif)](https://github.com/oneilltomhq/three-rs/pull/382)

[Thomas O’Neill](https://github.com/oneilltomhq) created [three-rs](https://github.com/oneilltomhq/three-rs), a Rust port of [Three.js](https://github.com/mrdoob/three.js). In this scene, the lights started in the right place but moved twice as fast in Rust. Two seconds in, Three.js’s image comparator flagged **4,346 pixels**. [See the fix](https://github.com/oneilltomhq/three-rs/pull/382).

Rust Anything replayed [four CPU workloads](examples/three-rs/README.md#four-workloads-on-apple-m4) covering scene visibility, cloth motion and two model loads. **All four matched.**

<details>
<summary>How a deliberately broken animation curve passed 4,308 checks</summary>

We planted a shortcut in a copy of the Rust code. When the two Bézier handles coincided inside a segment, it returned the input time. Only 33 of the first 449 curve calls sampled a time between the endpoints. None triggered the shortcut.

We added 504 inputs. Here’s one curve sample at time `0.015625` with handles `[0, 1, 0, 1]`.

```diff
- Three.js          0.5781250002259539
+ Rust shortcut     0.015625
```

The shortcut now failed **63 times**. The unchanged Rust implementation matched **4,812 of 4,812** calls across 15 functions. Eight exports were outside the adapter.

</details>

[Read the case study](examples/three-rs/README.md) · [Inspect three replay reports](examples/three-rs/README.md#what-rattle-anything-checked) · [See the upstream benchmarks](https://github.com/oneilltomhq/three-rs/pull/383)

## How Anthropic did it

Calling Claude twice with the same prompt can produce two different answers. So how did Anthropic check its Python and Rust versions of the Messages API against each other?

**They ran the model once.** The Python service handled the live request. The Rust version received a replay of the same model output. Comparing intermediate steps let the team pinpoint differences as small as two JSON keys appearing in a different order, without logging the prompt text.

In [Migrating our Messages API to Rust](https://www.anthropic.com/research/migrating-api-to-rust), Anthropic reports **about 70% less CPU per request** and **about 20% lower median time to first token**.

The lesson for your own port is to record the output of anything that can vary between runs. If both versions read the same recorded reply, you can compare how they handle it.

**Try [shadow replay](shadow-replay.md) from source.** Our example gives the same prompt two different answers. The port matches both. Change one letter in the outgoing prompt and Rust Anything stops at the first different byte, before sending the recorded answer. No model key needed.

### Our contributions to the Anthropic Rust SDK

Separately from Anthropic’s server migration, we submitted three regression tests to its [public Rust SDK](https://github.com/anthropics/anthropic-sdk-rust). The SDK already passed all three.

| What happens when… | What the test checks |
| --- | --- |
| [The connection drops after `message_stop`](https://github.com/anthropics/anthropic-sdk-rust/pull/5) | The text remains available, but finalizing the message reports the incomplete response and keeps the request ID. |
| [The caller cancels a wait for page two](https://github.com/anthropics/anthropic-sdk-rust/pull/6) | Resuming the iterator returns every item in order and fetches each page only once. |
| [The last retry fails](https://github.com/anthropics/anthropic-sdk-rust/pull/7) | The error carries the final response’s request ID, or no ID if that response omitted it. |

## How Shopify did it

Shopify rewrote its Storefront Renderer from Ruby to Rust in about 90 days, in time for Black Friday, with agents writing the Rust and saved examples of the Ruby behavior (they call them specs) judging every change: [90 days to Black Friday](https://shopify.engineering/rust) (Logan Martel, December 2026). In the article's numbers:

- 20 specs passing on day one, more than 34,000 by the end;
- nearly 20,000 pull requests merged by Black Friday;
- half the CPU and half the median response time of Ruby, with median server response time down 48%;
- about 350 billion requests over the five days of Black Friday and Cyber Monday, without a single incident.

Shopify did not use Rust Anything. It is the same approach, packaged for your app: recorded cases are the specs, `diff`, `gate` and `app replay` judge every change locally, `fuzz --keep`, `shadow` and `app shadow --keep` find the cases nobody wrote, and the front door moves one unit at a time with a kill switch. What their write-up teaches, and which command does each part: [porting guide](porting-guide.md) and [rollout](rollout.md).
