import type { ReactNode } from 'react'
import Footer from './Footer'

export function DataUse({ title, rows }: { title: string; rows: [string, string][] }) {
  return (
    <>
      <h3>{title}</h3>
      <ul>
        {rows.map(([label, text]) => (
          <li key={label}>
            <strong>{label}:</strong> {text}
          </li>
        ))}
      </ul>
    </>
  )
}

export default function LegalPage({ navbar, lang, children }: { navbar: ReactNode; lang?: string; children: ReactNode }) {
  return (
    <div className="min-h-screen bg-bg text-fg">
      <header className="sticky top-0 z-50 border-b border-line bg-bg/85 backdrop-blur-md">{navbar}</header>
      <div className="px-5 pt-12 pb-20 sm:px-8">
        <main id="main-content" lang={lang} className="void-md mx-auto max-w-3xl" tabIndex={-1}>
          {children}
        </main>
      </div>
      <Footer locale="en" />
    </div>
  )
}
