// Keep public examples limited to synthetic results. Licensed scripts live in the private MCP project.
export const securityChecks = [
  { id: 'access-policy', name: 'Access control' },
  { id: 'session-revocation', name: 'Session expiry' },
  { id: 'cookie-policy', name: 'Cookie policy' },
  { id: 'origin-policy', name: 'Cross-origin access' },
  { id: 'cache-isolation', name: 'Cache isolation' },
  { id: 'data-erasure', name: 'Data deletion' },
  { id: 'event-replay', name: 'Replay protection' },
  { id: 'rate-limits', name: 'Rate limits' },
  { id: 'log-redaction', name: 'Log redaction' },
  { id: 'audit-trail', name: 'Audit trail' },
  { id: 'release-integrity', name: 'Release integrity' },
] as const

export type SecurityCheck = typeof securityChecks[number]['id']

export function securityPrompt(id: SecurityCheck) {
  return `Use rust-anything-pro to call security_list. Fetch the ${id} manifest with security_get using {"name":"${id}","manifest":true}. Show the files and wait before saving or running anything.`
}
