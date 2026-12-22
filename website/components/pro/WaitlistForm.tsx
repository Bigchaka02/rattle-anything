import { useEffect, useState } from 'react'

type Props = {
  list: 'pro' | 'seller'
  noteLabel: string
  notePlaceholder: string
  button: string
  done: string
  secondary?: boolean
}

export default function WaitlistForm({ list, noteLabel, notePlaceholder, button, done, secondary }: Props) {
  const [ready, setReady] = useState(false)
  useEffect(() => setReady(true), [])
  const [state, setState] = useState<'idle' | 'sending' | 'done' | 'error'>('idle')
  const [error, setError] = useState('')

  async function submit(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault()
    if (state === 'sending') return
    const form = new FormData(e.currentTarget)
    setState('sending')
    try {
      const res = await fetch('/api/waitlist', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({
          list,
          email: form.get('email'),
          note: form.get('note'),
          website: form.get('website'),
        }),
      })
      const data = await res.json().catch(() => null)
      if (!res.ok || !data || typeof data !== 'object' || !('ok' in data) || data.ok !== true) {
        setError(
          res.status === 400
            ? 'Check your email address and try again.'
            : 'We couldn’t confirm your signup. Please retry or email hello@rustanything.ai.',
        )
        setState('error')
        return
      }
      setState('done')
    } catch {
      setError('Check your connection and try again. Your entries are still here.')
      setState('error')
    }
  }

  if (state === 'done') {
    return (
      <p role="status" className="rounded-lg border border-line bg-bg-soft px-4 py-3 text-sm">
        {done}
      </p>
    )
  }

  const id = (name: string) => `${list}-${name}`
  return (
    <form
      method="post"
      action="/api/waitlist"
      onSubmit={submit}
      className="flex flex-col gap-3 [@media(scripting:none)]:hidden"
    >
      <p className="text-sm text-muted">
        We store your email, optional note and signup time for this waitlist. Please leave out private information. Read our{' '}
        <a className="underline underline-offset-4 hover:text-rust" href="/privacy">
          privacy notice
        </a>{' '}
        or the{' '}
        <a className="underline underline-offset-4 hover:text-rust" href="/kvkk" lang="tr">
          KVKK aydınlatma metni
        </a>
        .
      </p>
      <label htmlFor={id('email')} className="text-sm font-medium">
        Email
      </label>
      <input
        id={id('email')}
        name="email"
        type="email"
        required
        maxLength={254}
        readOnly={state === 'sending'}
        autoComplete="email"
        placeholder="you@example.com"
        className="rounded-lg border border-line bg-bg px-3 py-2 text-fg focus:border-brand"
      />
      <label htmlFor={id('note')} className="text-sm font-medium">
        {noteLabel} <span className="font-normal text-muted">(optional)</span>
      </label>
      <input
        id={id('note')}
        name="note"
        type="text"
        maxLength={500}
        readOnly={state === 'sending'}
        placeholder={notePlaceholder}
        className="rounded-lg border border-line bg-bg px-3 py-2 text-fg focus:border-brand"
      />
      <input name="website" type="text" tabIndex={-1} autoComplete="off" aria-hidden className="hidden" />
      <button
        type="submit"
        disabled={!ready || state === 'sending'}
        className={
          secondary
            ? 'mt-1 rounded-[3px] border border-line px-4 py-2.5 text-[15px] font-medium hover:bg-brand-soft disabled:opacity-60'
            : 'mt-1 rounded-[3px] bg-rust px-4 py-2.5 text-[15px] font-semibold text-white hover:bg-rust/85 disabled:opacity-60 dark:text-[#160a04]'
        }
      >
        {state === 'sending' ? 'Joining…' : button}
      </button>
      {state === 'error' && (
        <p role="alert" className="text-sm text-bad">
          {error}
        </p>
      )}
    </form>
  )
}
