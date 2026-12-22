// Public catalog and results from synthetic examples. Licensed materials stay on the Pro MCP server.
type ProSkill = {
  id: string
  title: string
  description: string
  example?: string
  reference?: string
  source?: string
}

export const skillGroups: { id: string; title: string; skills: ProSkill[] }[] = [
  {
    id: 'review',
    title: 'Plan and review',
    skills: [
      {
        id: 'worth-it',
        title: 'Is Rust worth it?',
        description: 'Measure one real run and get a verdict, a realistic speedup range and the token cost of each plan, from recorded ports. Only refs and numbers leave your machine.',
      },
      {
        id: 'migration-review',
        title: 'Plan and review a migration',
        description: 'Choose a first module, check for missing inputs around business rules and prepare a printable report.',
      },
      {
        id: 'port-pitfalls',
        title: 'Check library behavior',
        description: 'Identify differences in rounding, sorting, string length and JSON output before choosing a Rust crate.',
      },
      {
        id: 'verify-ownership',
        title: 'Check who sees a write',
        description: 'After a clone or borrow fix for E0382, E0499 or E0502, check which handles share updates and which keep independent copies.',
        example: 'Both Rust versions compiled. Copying the value changed three intermediate reads even though the first and last snapshots matched. Sharing the handle matched all six phases of the Python example.',
      },
      {
        id: 'fix-diff-mismatches',
        title: 'Investigate failing cases',
        description: 'Group differences by cause, find a relevant porting recipe and rerun the cases that exposed the issue.',
      },
    ],
  },
  {
    id: 'evidence',
    title: 'Release evidence',
    skills: [
      {
        id: 'verify-backend-execution',
        title: 'Check which backend ran',
        description: 'Compare backend calls with what the caller received. Catch silent fallback, skipped work and missing effects in passing tests.',
        example: 'A shortcut test reported success. The trace showed that it returned before registering the key, and the listener received nothing.',
      },
      {
        id: 'verify-benchmark-evidence',
        title: 'Audit benchmark results',
        description: 'Recalculate medians from raw samples, flag missing baselines and check timing and memory against absolute and relative budgets.',
        example: 'Five runs each took 99 ms, but the summary claimed a median of 19 ms. The checker rejected the summary. With the median corrected, it flagged the 30 ms budget overrun.',
      },
      {
        id: 'verify-port-coverage',
        title: 'Audit migration coverage',
        description: 'Rebuild the completion percentage from a feature list and test counts. See which exclusions, deferred tasks and skipped tests sit outside it.',
      },
      {
        id: 'verify-upstream-drift',
        title: 'Review upstream changes',
        description: 'Compare two Git releases and track what the Rust port did with each change. Flag unresolved paths and missing or changed evidence files.',
      },
    ],
  },
  {
    id: 'lifecycle',
    title: 'App lifecycle',
    skills: [
      {
        id: 'verify-session-restore',
        title: 'Restore workspaces after a restart',
        description: 'Compare saved windows with the workspaces that actually reopen after quit, closing a window or launching with a specific folder.',
        example: 'Both projects were saved correctly. The port reopened a blank window after quit, failing one of eight checks across four restart scenarios.',
        reference: 'https://code.visualstudio.com/updates/v1_52#_restore-previous-session-windows',
        source: 'VS Code window restoration',
      },
      {
        id: 'verify-profile-isolation',
        title: 'Keep portable profiles separate',
        description: 'Check which installation reads and writes settings and extension state when portable copies and explicit profile paths compete.',
        example: 'All eight disk snapshots looked right. The access log showed that the second copy briefly read the first copy’s extension settings.',
        reference: 'https://code.visualstudio.com/docs/setup/portable',
        source: 'VS Code portable mode',
      },
      {
        id: 'verify-idle-work',
        title: 'Catch directory scans while idle',
        description: 'Compare idle directory reads on small and large projects. Check that a quiet cache still responds to changes.',
        example: 'Over five idle ticks, a full rescan each tick produced 20 reads for four directories and 320 for 64. The cached version needed zero idle reads and detected a later change on refresh.',
        reference: 'https://docs.rs/notify/9.0.0/notify/struct.Config.html#method.with_poll_interval',
        source: 'Rust file watcher polling intervals',
      },
      {
        id: 'verify-child-processes',
        title: 'Check child process cleanup',
        description: 'Inspect process traces for console flashes, late exits and helpers left running after success, failure or cancellation.',
        example: 'All three tasks returned the expected reply. One flashed a console and another left a helper running 200 ms after cancellation. Only one passed.',
        reference: 'https://nodejs.org/api/child_process.html#subprocesskillsignal',
        source: 'Node.js child process behavior',
      },
    ],
  },
  {
    id: 'data',
    title: 'Services and data',
    skills: [
      {
        id: 'port-web-server',
        title: 'Move an HTTP service',
        description: 'Port one route at a time and check status codes, headers, query parameters and error responses.',
      },
      {
        id: 'port-partial-updates',
        title: 'Verify partial updates',
        description: 'Read the saved record after a PATCH request. Check what happens when a field is omitted, cleared or set to false.',
        example: 'Eight simulated responses returned 204 on both sides. Two records differed. Distinguishing a missing field from an explicit null restored all eight.',
        reference: 'https://docs.rs/serde_with/latest/serde_with/rust/double_option/',
        source: 'Serde field presence',
      },
      {
        id: 'port-database-layer',
        title: 'Migrate database access',
        description: 'Check how Rust handles nulls, numeric types, row ordering and transaction outcomes.',
      },
      {
        id: 'port-erp-reports',
        title: 'Reconcile invoice exports',
        description: 'Compare individual rows and CSV formatting to catch billing errors that cancel out in the grand total.',
      },
    ],
  },
  {
    id: 'interfaces',
    title: 'Packages and interfaces',
    skills: [
      {
        id: 'port-cli',
        title: 'Preserve a CLI contract',
        description: 'Keep help text, exit codes and output streams consistent for scripts that depend on them.',
      },
      {
        id: 'verify-native-install',
        title: 'Check the installed npm package',
        description: 'Inspect the platform dependency and binary. An optional load test checks which backend the installed package selects.',
        example: 'Two test calls gave the same answers on a Mac with and without the platform package installed. The second installation silently used JavaScript.',
        reference: 'https://github.com/npm/cli/issues/4828',
        source: 'npm platform dependency report',
      },
      {
        id: 'port-python-bindings',
        title: 'Preserve Python behavior',
        description: 'Check which calls a Rust extension accepts and whether changes to a shared list remain visible to Python callers.',
        example: 'Appending an item returned None in both versions. Only the Python version kept the change. Returning a shared list from Rust restored the expected behavior.',
        reference: 'https://github.com/PyO3/pyo3/discussions/3223',
        source: 'PyO3 discussion on copying',
      },
    ],
  },
  {
    id: 'runtime',
    title: 'Messages and streams',
    skills: [
      {
        id: 'verify-shadow-replay',
        title: 'Replay a live dependency once',
        description: 'Check each outbound request before giving the port its recorded reply. Find the first checkpoint that diverges.',
        example: 'Two identical prompts produced four different replies across two requests. Changing the first prompt stops replay before it receives a reply.',
      },
      {
        id: 'verify-sse-framing',
        title: 'Check server-sent events at every byte split',
        description: 'Split a stream inside UTF-8 characters, line endings and event delimiters. Check the events delivered to the caller.',
        example: 'The demo splits a crab emoji across reads. Decoding each chunk independently corrupts the event even when the HTTP response succeeds.',
      },
      {
        id: 'verify-retry-budget',
        title: 'Check rate limits and retry budgets',
        description: 'Use a virtual clock to compare 429 and 503 retries against a deadline and an attempt limit.',
        example: 'A two-second Retry-After delays the second attempt to 2,000 ms. A five-second delay exceeds the three-second budget.',
      },
      {
        id: 'verify-cancellation',
        title: 'Catch work that continues after cancellation',
        description: 'Interrupt before dispatch, during backoff and in flight. Count tasks and writes after the caller has gone away.',
        example: 'A late successful response arrives at 700 ms. A cancelled caller must leave no tasks or commits behind.',
      },
      {
        id: 'verify-schema-evolution',
        title: 'Preserve fields added by newer clients',
        description: 'Round-trip unfamiliar fields, nulls and new enum values through a typed relay. Reject malformed required IDs.',
        example: 'A relay that copies only familiar fields loses a nested object while still returning the correct ID.',
      },
      {
        id: 'verify-credential-scope',
        title: 'Keep credentials inside the intended origin',
        description: 'Inspect synthetic authorization markers across same-origin redirects, host changes, port changes and a second client.',
        example: 'A redirect to another port on the same host must lose the first client’s marker under this policy.',
      },
      {
        id: 'verify-stream-memory',
        title: 'Measure memory as streams grow',
        description: 'Increase the stream from 256 KiB to 32 MiB. Track peak allocations, bytes consumed and outstanding buffers.',
        example: 'The example deliberately retains every 4 KiB chunk. It can deliver all bytes and still exceed the 256 KiB budget.',
      },
      {
        id: 'verify-http-platforms',
        title: 'Compare HTTP behavior across three operating systems',
        description: 'Run the same response bytes on Linux, macOS and Windows. Check chunk decoding, truncated bodies and header lookup.',
        example: 'The harness rejects a partial body advertised as four bytes when only two arrive. It requires separate captures from all three systems.',
      },
      {
        id: 'port-protobuf-relay',
        title: 'Preserve newer Protobuf fields',
        description: 'Send a newer message through an older relay. Check what survives when the relay forwards or edits the message.',
        example: 'The first Rust relay preserved the selected fields in 2 of 8 cases. The fix passed all 8. Only 4 outputs matched the Python bytes exactly. Signed messages can require a separate byte check.',
        reference: 'https://protobuf.dev/programming-guides/proto3/#unknowns',
        source: 'Protobuf unknown fields',
      },
      {
        id: 'verify-message-streams',
        title: 'Check when a streamed answer is safe to save',
        description: 'Compare what appeared on screen, how the stream ended and which messages reached storage.',
        example: 'A client that saved at message_stop passed 6 of 7 offline cases. It missed a late overload error. Reading through the end with the Anthropic Rust SDK mock passed all 7.',
        reference: 'https://github.com/anthropics/anthropic-sdk-rust',
        source: 'Anthropic Rust SDK',
      },
      {
        id: 'verify-client-recovery',
        title: 'Catch duplicate page requests and stale error IDs',
        description: 'Pause a page request, resume it and count every fetch. Check the final error ID after a retry and look for synthetic secrets in diagnostics.',
        example: 'The offline demo returned all five items in order, but requested the second page twice. It passed 4 of 5 cases. Reusing the pending request passed all 5.',
      },
      {
        id: 'verify-agent-effects',
        title: 'Catch duplicate tool calls',
        description: 'Test incomplete arguments, cancellations and retries against an offline receiver. Count both requests and saved orders.',
        example: 'The receiver saved a tea order but the reply was lost. Retrying with a new key saved it twice. The client passed 9 of 12 cases. Reusing the key with a receiver that enforces it passed all 12.',
      },
      {
        id: 'verify-stream-boundaries',
        title: 'Check streamed text',
        description: 'Split a byte stream at different positions to catch damaged UTF-8 characters and broken line endings.',
        example: 'Three different splits inside one emoji corrupted the text. Keeping incomplete bytes until the next read fixed all three. The repaired reader passed all 17 ways we split or delivered the input.',
        reference: 'https://github.com/actions/toolkit/issues/2554',
        source: 'GitHub Actions streaming report',
      },
      {
        id: 'port-async-writes',
        title: 'Resume interrupted writes',
        description: 'Interrupt a Tokio write at each byte boundary and check for dropped or duplicated bytes on the same stream.',
        example: 'We interrupted a five-byte write at each of four positions. Retrying from the beginning duplicated bytes every time. Sending only the remaining bytes passed all four.',
        reference: 'https://docs.rs/tokio/latest/tokio/io/trait.AsyncWriteExt.html#method.write_all',
        source: 'Tokio cancellation behavior',
      },
      {
        id: 'verify-json-ids',
        title: 'Keep large JSON IDs distinct',
        description: 'Follow identifiers from a Rust response through JavaScript parsing. Check for lost digits, type changes and collisions.',
        example: 'Rust sent three consecutive integers starting at 9,007,199,254,740,991. JavaScript read only two distinct values. When both sides agreed to use decimal strings, all three IDs survived.',
        reference: 'https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER',
        source: 'JavaScript safe integers',
      },
    ],
  },
  {
    id: 'recovery',
    title: 'Jobs and recovery',
    skills: [
      {
        id: 'verify-job-retries',
        title: 'Catch duplicate job effects',
        description: 'Replay interrupted jobs in a test environment. Check what a retry did to the recipient, even when the job finished successfully.',
        example: 'Eight jobs finished successfully, but a simulated notification service recorded ten deliveries. Reusing a stable key for each job let the service discard the two duplicates.',
        reference: 'https://docs.bullmq.io/patterns/idempotent-jobs',
        source: 'BullMQ retry guidance',
      },
      {
        id: 'verify-kafka-recovery',
        title: 'Check Kafka restart safety',
        description: 'Compare committed offsets with completed work in each partition. Find messages a consumer could skip after a crash.',
        example: 'Message 11 finished before message 10. Committing offset 12 at that point would skip message 10 on restart. Waiting until both writes were durable closed the gap in the trace.',
        reference: 'https://docs.rs/rdkafka/latest/rdkafka/consumer/trait.Consumer.html#tymethod.commit',
        source: 'Rust Kafka consumer commits',
      },
      {
        id: 'port-daily-schedules',
        title: 'Keep daily jobs on local time',
        description: 'Compare a full year of planned runs, including dates when a local time occurs twice or disappears.',
        example: 'A 9 a.m. New York job ran an hour off on two dates in our 2026 simulation. Using calendar days instead of 24-hour intervals matched all 365 dates.',
        reference: 'https://docs.rs/chrono/latest/chrono/struct.Days.html',
        source: 'Chrono calendar arithmetic',
      },
    ],
  },
  {
    id: 'files',
    title: 'Files and state',
    skills: [
      {
        id: 'verify-file-identity',
        title: 'Keep distinct files separate',
        description: 'Replay recorded file opens and watcher updates. Check whether the cache respects the volume’s rules for case-sensitive paths.',
        example: 'Lib.rs and lib.rs held different text. Opening either one first caused the cache to serve its contents for both names.',
      },
      {
        id: 'verify-save-outcomes',
        title: 'Protect edits during a save',
        description: 'Check the save reply, unsaved indicator and reopened bytes when users keep typing during an asynchronous write.',
        example: 'An older save marked a newer edit as saved. Even after a second save, reopening the file showed the old text. The fix passed all 22 checkpoints.',
      },
      {
        id: 'verify-state-upgrades',
        title: 'Recover interrupted upgrades',
        description: 'Check that drafts and settings survive an ID change across two stores, including partial writes, conflicts and restarts.',
        example: 'An interrupted upgrade deleted the old draft before finishing the new copy. The recovery test checked both records after interruption, retry and a repeat run.',
      },
    ],
  },
  {
    id: 'editors',
    title: 'Editors and input',
    skills: [
      {
        id: 'verify-editor-behavior',
        title: 'Compare recorded editor actions',
        description: 'Replay traces from both editors offline. Flag different edits, timeouts and empty results where a provider should return data.',
        example: 'Both editors reported a successful edit and save. For the same selection, one replaced an emoji with X and the other kept the emoji and added X after it.',
      },
      {
        id: 'verify-extension-contracts',
        title: 'Compare bundled extensions',
        description: 'Inspect packaged manifests for missing extensions, changed commands, platform shortcuts and setting defaults before testing live behavior.',
        example: 'Both builds declared the same command. The conditions for enabling it and showing it in the command palette had changed.',
        reference: 'https://code.visualstudio.com/api/extension-guides/command',
        source: 'VS Code command declarations',
      },
      {
        id: 'verify-command-routing',
        title: 'Follow a keystroke through a plugin',
        description: 'Track focus, command overrides and delegation to the default handler. Catch dropped or duplicate edits and handlers that stay active after removal.',
        example: 'Every text field ended with the expected contents. One of nine steps exposed a removed handler that still received input.',
      },
      {
        id: 'verify-stale-results',
        title: 'Catch stale search results',
        description: 'Inspect each update when asynchronous requests finish out of order. Spot late results, errors and cleanup that affect a newer request.',
        example: 'All eight scenarios ended on the right result. One listener briefly received an older result before the correct one returned.',
      },
      {
        id: 'verify-input-units',
        title: 'Check scrolling and zoom',
        description: 'Compare wheel and pixel input across display scales. Check the final scroll position and zoom level against the chosen policy.',
        example: 'All 96 inputs decoded correctly. Under the selected policy, 16 scroll positions and 16 zoom levels still differed.',
      },
    ],
  },
  {
    id: 'media',
    title: 'Media exports',
    skills: [
      {
        id: 'verify-audio-cuts',
        title: 'Locate audio differences at a cut',
        description: 'Find the first changed PCM frame and channel after a seek, trim or resample.',
      },
      {
        id: 'verify-frame-reuse',
        title: 'Check cached video frames',
        description: 'Compare pixels, transparency and presentation times to catch stale overlays or missing holds.',
      },
      {
        id: 'verify-keyframe-seeks',
        title: 'Check keyframe seeks',
        description: 'Compare an MP4 or MOV seek index with packet timestamps to find missing keyframes or shifted edits.',
      },
      {
        id: 'verify-parallel-exports',
        title: 'Compare serial and parallel exports',
        description: 'Find missing frames, repeated frames and stale overlays where workers join their output.',
      },
      {
        id: 'verify-thumbnail-refresh',
        title: 'Check thumbnail refreshes',
        description: 'Catch cached previews that reappear after an image is hidden, redacted or deleted.',
      },
      {
        id: 'verify-track-selection',
        title: 'Check selected tracks',
        description: 'Verify which decoders started and which files were exported when a user left a track unchecked.',
      },
    ],
  },
]

export const proSkills = skillGroups.flatMap(group => group.skills)
