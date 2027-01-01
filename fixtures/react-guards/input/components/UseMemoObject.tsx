import { useMemo } from 'react'

export function UseMemoObject({ items }: Props) {
  const grouped = useMemo(
    () => items.filter((i) => i.active).reduce((acc, i) => acc.concat(i.tags), []),
    [items]
  )
  return <pre>{JSON.stringify(grouped)}</pre>
}
