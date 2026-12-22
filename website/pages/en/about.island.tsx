import Navbar from '../../components/site/Navbar' with { island: 'load' }
import Footer from '../../components/site/Footer'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'
import { REPO_URL } from '../../lib/site'

const LOCALE = 'en'
const REAL_WORLD = `${REPO_URL}/blob/main/docs/real-world.md`

export default function About() {
  const m = messages(LOCALE)
  return (
    <div className="min-h-screen bg-bg text-fg">
      <header className="sticky top-0 z-50 border-b border-line bg-bg/85 backdrop-blur-md">
        <Navbar currentPath="/about" locale={LOCALE} ui={m.ui} nav={localizedNav(LOCALE)} />
      </header>
      <div className="px-5 pt-12 pb-20 sm:px-8">
        <main id="main-content" className="void-md mx-auto max-w-2xl" tabIndex={-1}>
          <img
            src="https://github.com/erkamyaman.png?size=192"
            width={96}
            height={96}
            alt="Erkam Yaman"
            className="mb-6 rounded-full"
          />
          <h1>About the author</h1>
          <p>
            I'm Erkam Yaman (kæm), an OSS maintainer based in Istanbul. I founded Rust Anything (17k+ ⭐) and I'm building{' '}
            <a href="https://github.com/erkamyaman/rustify">Rustify</a>, its desktop app.
          </p>
          <h2>Why I built Rust Anything</h2>
          <p>
            I wanted to move slow code to Rust while keeping the behavior people rely on. Rust Anything records what
            the original does and replays those same inputs against the Rust version. Rustify lets you do that for a
            function, a CLI app or an HTTP server.
          </p>
          <h2>Other work</h2>
          <p>
            I work at Kolay Randevu and contribute to Angular's docs and tooling. I also created{' '}
            <a href="https://angularians.dev">Angularians</a>, <a href="https://slide-ng.dev">slide.ng</a> and{' '}
            <a href="https://angular-docs.tr">angular-docs.tr</a>. I participate in{' '}
            <a href="https://openai.com/form/codex-for-oss/">Codex for Open Source</a> and{' '}
            <a href="https://claude.com/contact-sales/claude-for-oss">Claude for Open Source</a>.
          </p>
          <h2>Measured ports</h2>
          <p>
            Two real ports so far, both <a href={REAL_WORLD}>measured and written up</a>: Prettier, 18.8x to 19.8x faster
            on 2,360 files the port covers. Across the full CLI recording, 7.9% of cases fell back to Prettier.
            The json-server port used 3.5 MB at idle compared with 74 MB for Node and matched 514 recorded HTTP
            cases with no fallback. <a href="/verify">See the verification results</a>.
          </p>
          <h2>Contact</h2>
          <p>
            The CLI is free and open source (MIT). <a href="/pro">Pro</a> is an optional paid service. You can reach me at{' '}
            <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a> or on GitHub as{' '}
            <a href="https://github.com/erkamyaman">@erkamyaman</a>. More about me and my other projects is on{' '}
            <a href="https://erkamyaman.dev">erkamyaman.dev</a>.
          </p>
        </main>
      </div>
      <Footer locale={LOCALE} />
    </div>
  )
}
