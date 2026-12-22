import lookup from '../../content/pro-lookup.json'
import proof from '../../content/pro-http.json'
import { REPO_URL } from '../../lib/site'

const result = lookup.structuredContent
const rows = proof.rows
const choices = [
  ['raw', 'send()'],
  ['checked', 'error_for_status()'],
  ['strict', 'status().is_success()'],
] as const
const remaining = rows.filter((row) => row.axios !== row.checked).map((row) => row.status)
const sources = `${REPO_URL}/blob/main/website/content`
const summary = 'flex cursor-pointer items-center justify-between gap-2 py-3 text-sm font-semibold text-[#ffc09f]'

export default function LookupDemo() {
  return (
    <figure
      id="lookup"
      aria-labelledby="lookup-caption"
      className="min-w-0 scroll-mt-24 rounded-xl border border-line bg-screen text-screen-fg"
    >
      <figcaption id="lookup-caption" className="flex flex-wrap justify-between gap-2 border-b border-white/15 px-5 py-4 font-mono text-xs text-[#c4c6c6]">
        <span>Pro · {lookup.tool}</span>
        <span>Local MCP run · 18 Dec 2026</span>
      </figcaption>
      <div className="p-5 sm:px-6">
        <h2 className="flex flex-wrap items-baseline gap-3 font-mono text-xl font-medium sm:text-2xl">
          {result.package} <span className="text-[#e0763f]">→</span> {result.crates[0].name}
        </h2>
        <p className="mt-3 text-[15px] leading-relaxed">
          Axios rejects anything outside 2xx. The lookup points to the check below: only <code>status().is_success()</code> matched it on every response.
        </p>
        <details className="group mt-1">
          <summary className={summary}>
            Inspect the lookup <span aria-hidden="true" className="group-open:rotate-45">+</span>
          </summary>
          <div className="pb-4 text-sm leading-relaxed">
            <p>We ran the Pro server locally with a test account. Each difference says whether a recorded check backs it (<code>verified</code>). The catalog marks the entry as a whole {result.reviewed ? 'reviewed' : 'unreviewed'}.</p>
            <pre className="my-3 whitespace-pre-wrap rounded-md bg-white/5 p-3 text-xs [overflow-wrap:anywhere]">
              <code>{JSON.stringify(lookup, null, 2)}</code>
            </pre>
            <a href={`${sources}/pro-lookup.json`} className="underline underline-offset-4">Saved lookup JSON</a>
          </div>
        </details>
        <section aria-labelledby="pro-test" className="border-y border-white/15 py-4">
          <h3 id="pro-test" className="font-semibold">Which responses count as errors?</h3>
          <p className="mt-1 text-sm text-[#c4c6c6]">Our separate check compared Axios {proof.axios} and Reqwest {proof.reqwest}.</p>
          <ol className="mt-4 space-y-3">
            {choices.map(([key, label]) => {
              const matches = rows.filter((row) => row[key] === row.axios).length
              return (
                <li key={key}>
                  <div className="flex flex-wrap justify-between gap-1 font-mono text-xs sm:text-[13px]">
                    <code>{label}</code>
                    <span className={matches === rows.length ? 'text-[#6edba8]' : ''}>
                      {matches}/{rows.length} match
                    </span>
                  </div>
                  <div className="mt-1.5 flex gap-1" aria-hidden="true">
                    {rows.map((row) => (
                      <span key={row.status} className={`h-1.5 flex-1 rounded-xs ${row[key] === row.axios ? 'bg-[#54c491]' : 'bg-white/20'}`} />
                    ))}
                  </div>
                </li>
              )
            })}
          </ol>
          <div aria-hidden="true" className="mt-1.5 flex gap-1 text-center font-mono text-[11px] text-[#c4c6c6]">
            {rows.map((row) => <span key={row.status} className="flex-1">{row.status}</span>)}
          </div>
          <p className="mt-4 text-sm leading-relaxed">
            The suggested fix still accepts {remaining.join(' and ')}. Checking for 2xx matched Axios on all {rows.length} responses.
          </p>
        </section>
        <details className="group pt-1 text-sm leading-relaxed">
          <summary className={summary}>
            See each result and rerun <span aria-hidden="true" className="group-open:rotate-45">+</span>
          </summary>
          <table aria-label="HTTP status decisions" className="w-full text-right font-mono text-xs">
            <thead>
              <tr>
                {['HTTP', 'Axios', 'Raw', 'Fix', '2xx'].map((name) => (
                  <th key={name} scope="col" className="py-2 first:text-left">{name}</th>
                ))}
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr key={row.status} className="border-t border-white/10">
                  <th scope="row" className="py-1.5 text-left">{row.status}</th>
                  <td>{row.axios ? 'OK' : 'Err'}</td>
                  {choices.map(([key]) => (
                    <td key={key} className={row[key] === row.axios ? '' : 'text-[#ffc09f]'}>{row[key] ? 'OK' : 'Err'}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
          <p className="mt-3">
            Raw uses <code>send()</code>. Fix adds <code>error_for_status()</code>. We compared success and error decisions only.
            The 302 had no Location header. Redirect chains, JSON parsing and error details remain untested.
          </p>
          <p className="mt-3">From a checkout with Rust and Node.js, run the check for free.</p>
          <pre className="my-3 whitespace-pre-wrap rounded-md bg-white/5 p-3 text-xs [overflow-wrap:anywhere]">
            <code>{'cd demo/pro-http\nnpm ci --ignore-scripts\nnode check.mjs'}</code>
          </pre>
          <div className="flex flex-wrap gap-x-4 gap-y-2 underline underline-offset-4">
            <a href={`${REPO_URL}/tree/main/demo/pro-http`}>Test source</a>
            <a href={`${sources}/pro-http.json`}>Results JSON</a>
            <a href="https://axios-http.com/docs/handling_errors">Axios errors</a>
            <a href={`https://docs.rs/reqwest/${proof.reqwest}/reqwest/blocking/struct.Response.html#method.error_for_status`}>Reqwest docs</a>
          </div>
        </details>
        <a href="/verify#replay" className="block pt-1 text-sm underline underline-offset-4">See the free verifier catch a changed response</a>
      </div>
    </figure>
  )
}
