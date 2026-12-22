import type { Messages } from '../../lib/messages/en'
import { useEffect, useState } from 'react'
import { MonitorIcon, MoonIcon, SunIcon } from './icons'

type Mode = 'dark' | 'light' | 'system'
const ORDER: Mode[] = ['dark', 'light', 'system']

function readMode(): Mode {
  try {
    const t = localStorage.getItem('theme')
    return t === 'light' || t === 'system' ? t : 'dark'
  } catch {
    return 'dark'
  }
}

function apply(mode: Mode) {
  const dark = mode === 'dark' || (mode === 'system' && matchMedia('(prefers-color-scheme: dark)').matches)
  document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light')
}

// Both controls share the same in-memory selection, even without browser storage.
export function useTheme() {
  const [saved, setMode] = useState<Mode | null>(null)
  const mode = saved ?? 'dark'
  useEffect(() => setMode(readMode()), [])
  useEffect(() => {
    if (!saved) return
    apply(saved)
    if (saved !== 'system') return
    const query = matchMedia('(prefers-color-scheme: dark)')
    const update = () => apply('system')
    query.addEventListener('change', update)
    return () => query.removeEventListener('change', update)
  }, [saved])
  const next = ORDER[(ORDER.indexOf(mode) + 1) % ORDER.length]
  function cycle() {
    try {
      localStorage.setItem('theme', next)
    } catch {}
    setMode(next)
  }
  return { mode, next, cycle, ready: saved !== null }
}

export default function ThemeToggle({
  withLabel = false,
  ui,
  theme,
}: {
  withLabel?: boolean
  ui: Messages['ui']
  theme: ReturnType<typeof useTheme>
}) {
  const { mode, next, cycle, ready } = theme
  const LABEL: Record<Mode, string> = { dark: ui.themeDark, light: ui.themeLight, system: ui.themeSystem }
  const Icon = mode === 'light' ? SunIcon : mode === 'dark' ? MoonIcon : MonitorIcon
  return (
    <button
      type="button"
      disabled={!ready}
      onClick={cycle}
      className={`inline-flex h-8 items-center gap-2 rounded-md text-sm text-muted hover:bg-bg-soft hover:text-fg ${withLabel ? 'px-2' : 'w-8 justify-center'}`}
      aria-label={`${ui.theme}: ${LABEL[mode]}. ${ui.themeSwitch} ${LABEL[next]}`}
      title={`${ui.theme}: ${LABEL[mode]}`}
    >
      <Icon />
      {withLabel && <span>{LABEL[mode]}</span>}
    </button>
  )
}
