import { memo } from 'react'

export const MemoStable = memo(function MemoStable({ count }: { count: number }) {
  const rows = Array.from({ length: count })
  const style = { rows: rows.length }
  return <span style={style}>{count}</span>
})
