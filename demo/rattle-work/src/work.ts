export function distance(a: string, b: string): number {
  let row = Array.from({ length: b.length + 1 }, (_, i) => i)
  for (let i = 1; i <= a.length; i++) {
    const next = [i]
    for (let j = 1; j <= b.length; j++) {
      const swap = row[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1)
      next.push(Math.min(row[j] + 1, next[j - 1] + 1, swap))
    }
    row = next
  }
  return row[b.length]
}

export function primes(limit: number): number {
  const composite = new Array<boolean>(limit + 1).fill(false)
  let count = 0
  for (let n = 2; n <= limit; n++) {
    if (composite[n]) continue
    count++
    for (let m = n * n; m <= limit; m += n) composite[m] = true
  }
  return count
}
