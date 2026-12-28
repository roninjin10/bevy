/** A small line differ: the edits here are a few inserted lines in files under 1,000 lines. */

type Edit = readonly [" " | "-" | "+", string]

const edits = (a: ReadonlyArray<string>, b: ReadonlyArray<string>): Array<Edit> => {
  let head = 0
  while (head < a.length && head < b.length && a[head] === b[head]) head++
  let tail = 0
  while (tail < a.length - head && tail < b.length - head && a[a.length - 1 - tail] === b[b.length - 1 - tail]) tail++
  const x = a.slice(head, a.length - tail)
  const y = b.slice(head, b.length - tail)
  // Longest common subsequence of the lines between the shared head and tail.
  const width = y.length + 1
  const best = new Uint32Array((x.length + 1) * width)
  for (let i = x.length - 1; i >= 0; i--) {
    for (let j = y.length - 1; j >= 0; j--) {
      best[i * width + j] = x[i] === y[j]
        ? best[(i + 1) * width + j + 1]! + 1
        : Math.max(best[(i + 1) * width + j]!, best[i * width + j + 1]!)
    }
  }
  const middle: Array<Edit> = []
  let i = 0
  let j = 0
  while (i < x.length || j < y.length) {
    if (i < x.length && j < y.length && x[i] === y[j]) {
      middle.push([" ", x[i]!])
      i++
      j++
    } else if (i < x.length && (j === y.length || best[(i + 1) * width + j]! >= best[i * width + j + 1]!)) middle.push(["-", x[i++]!])
    else middle.push(["+", y[j++]!])
  }
  return [
    ...a.slice(0, head).map((line): Edit => [" ", line]),
    ...middle,
    ...a.slice(a.length - tail).map((line): Edit => [" ", line])
  ]
}

/** A git-format patch for one modified file, applicable with `patch -p1`. Both texts must end in a newline. */
export const unifiedDiff = (path: string, before: string, after: string): string => {
  if (before === after) return ""
  if (!before.endsWith("\n") || !after.endsWith("\n")) throw new Error(`${path} must end in a newline`)
  const all = edits(before.slice(0, -1).split("\n"), after.slice(0, -1).split("\n"))
  const context = 3
  const keep = all.map((_, index) => all.slice(Math.max(0, index - context), index + context + 1).some(([kind]) => kind !== " "))
  let out = `diff --git a/${path} b/${path}\n--- a/${path}\n+++ b/${path}\n`
  let oldLine = 1
  let newLine = 1
  for (let index = 0; index < all.length;) {
    if (!keep[index]) {
      oldLine++
      newLine++
      index++
      continue
    }
    let end = index
    while (end < all.length && keep[end]) end++
    const hunk = all.slice(index, end)
    const olds = hunk.filter(([kind]) => kind !== "+").length
    const news = hunk.filter(([kind]) => kind !== "-").length
    out += `@@ -${oldLine},${olds} +${newLine},${news} @@\n${hunk.map(([kind, line]) => `${kind}${line}\n`).join("")}`
    oldLine += olds
    newLine += news
    index = end
  }
  return out
}
