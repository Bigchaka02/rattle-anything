import Navbar from '../../components/site/Navbar' with { island: 'load' }
import LegalPage from '../../components/site/LegalPage'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'
import { PORTAL_URL } from '../../lib/pro'

export default function Terms() {
  return (
    <LegalPage
      navbar={<Navbar currentPath="/terms" locale="en" ui={messages('en').ui} nav={localizedNav('en')} />}
    >
      <h1>Terms of service</h1>
      <p>Last updated: 19 December 2026.</p>
      <p>
        These terms cover rustanything.ai and Rust Anything Pro, run by Erkam Yaman in Istanbul, Türkiye. Contact:{' '}
        <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a>.
      </p>

      <h2>The free tool</h2>
      <p>
        The Rust Anything CLI is open source under the{' '}
        <a href="https://github.com/erkamyaman/rust-anything#license">MIT license</a>. That license covers how you may
        use, change and share it.
      </p>

      <h2>Pro subscriptions</h2>
      <ul>
        <li>The <a href="/pro">Pro page</a> shows what each plan includes and what it costs.</li>
        <li>A Pro license is for one developer. Keep your key private and do not share or resell it.</li>
        <li>We may stop a key that is shared, resold or used to attack the service.</li>
      </ul>

      <h2>Payment, renewal and cancellation</h2>
      <p>
        <a href="https://polar.sh/legal/terms">Polar</a> is the seller of your subscription. It takes payment and handles
        tax and invoices. A subscription renews each month or year until you cancel. Cancel from the link in your
        receipt or the <a href={PORTAL_URL}>customer portal</a>. Your access continues until the end of the period you
        paid for.
      </p>

      <h2>Refunds</h2>
      <p>
        Email <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a> with your order reference. These terms do
        not limit any right to withdraw or get a refund that consumer law gives you.
      </p>

      <h2>What the results mean</h2>
      <p>
        A passing check means the Rust code matched the cases you recorded. It does not prove that the code is correct
        or secure for every input. Review and test a port before you rely on it.
      </p>

      <h2>Liability</h2>
      <p>
        We provide the website and Pro as they are and cannot promise that they will always be available or free of
        errors. As far as the law allows, we are not liable for indirect losses such as lost profit or lost data.
        Nothing here limits liability that the law does not let us limit.
      </p>

      <h2>Privacy and changes</h2>
      <p>
        The <a href="/privacy">privacy page</a> explains what data we use. If we change these terms, we update the date
        above. We email subscribers before a change that affects a paid plan.
      </p>
    </LegalPage>
  )
}
