import { proSkills, skillGroups } from '../../lib/proSkills'

const link = 'underline decoration-line underline-offset-4 hover:text-rust hover:decoration-current'

export default function SkillCatalog() {
  return (
    <section id="skills" aria-labelledby="skills-title" className="mt-14 scroll-mt-24 border-t border-line pt-10">
      <div className="grid items-start gap-x-14 gap-y-9 lg:grid-cols-[1fr_2fr]">
        <div className="lg:[@media(min-height:760px)]:sticky lg:top-24">
          <h2 id="skills-title" className="font-display text-3xl font-semibold tracking-tight text-balance">
            {proSkills.length} migration skills
          </h2>
          <p className="mt-3 max-w-lg leading-relaxed text-muted">
            Choose a task and ask your coding agent for the skill by name through the Pro MCP server.
          </p>
          <nav aria-label="Skill categories" className="my-6 grid gap-3 text-[15px]">
            {skillGroups.map(group => (
              <a key={group.id} href={'#skills-' + group.id} className="flex max-w-xs justify-between gap-3 hover:text-rust">
                <span className={link}>{group.title}</span>
                <span className="font-mono text-sm text-muted">{group.skills.length}</span>
              </a>
            ))}
          </nav>
          <a href="/pro/setup#install-skills" className="inline-block font-medium text-rust underline underline-offset-4">
            How to install a skill
          </a>
        </div>
        <div className="min-w-0 space-y-10">
          {skillGroups.map(group => (
            <section key={group.id} aria-labelledby={'skills-' + group.id}>
              <h3 id={'skills-' + group.id} className="scroll-mt-24 border-b border-line pb-3 font-display text-xl font-semibold">
                {group.title}
              </h3>
              {group.id === 'runtime' && (
                <p className="mt-3 text-sm text-muted">
                  The eight replay and client checks below use the{' '}
                  <a className="text-rust underline" href="https://github.com/erkamyaman/rust-anything/blob/main/docs/shadow-replay.md">CLI built from source</a>.
                </p>
              )}
              <dl className="divide-y divide-line">
                {group.skills.map(skill => (
                  <div key={skill.id} id={skill.id} className="scroll-mt-24 py-4 last:pb-0 target:border-l-2 target:border-rust target:pl-4">
                    <dt className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                      <span className="text-[17px] font-semibold">{skill.title}</span>
                      <a href={'#' + skill.id} className="text-rust underline-offset-4 hover:underline">
                        <code className="font-mono text-[13px]">{skill.id}</code>
                      </a>
                    </dt>
                    <dd className="mt-1.5 max-w-2xl text-[15px] leading-relaxed text-muted">
                      {skill.description}
                      {skill.example && (
                        <details className="group mt-1 text-sm">
                          <summary className="flex w-fit cursor-pointer items-center gap-2 py-1 font-medium text-fg hover:text-rust">
                            <span aria-hidden="true" className="text-rust group-open:rotate-45">+</span>
                            Test example<span className="sr-only"> for {skill.title}</span>
                          </summary>
                          <div className="mt-2 border-l-2 border-rust pl-4 leading-relaxed">
                            <p>{skill.example}</p>
                            <p className="mt-2">
                              Synthetic example
                              {skill.reference && <> · <a className={link} href={skill.reference}>{skill.source}</a></>}
                            </p>
                          </div>
                        </details>
                      )}
                    </dd>
                  </div>
                ))}
              </dl>
            </section>
          ))}
        </div>
      </div>
    </section>
  )
}
