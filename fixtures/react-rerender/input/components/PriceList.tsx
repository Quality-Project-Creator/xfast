import { useMemo } from 'react'

export function PriceList({ items }: Props) {
  const sorted = useMemo(() => items.filter((i) => i.price > 0).map(format).slice(0, 5), [items])
  return <ul>{sorted.map((p) => <li key={p}>{p}</li>)}</ul>
}
