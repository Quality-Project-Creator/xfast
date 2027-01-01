import { memo } from 'react'

export const StableBadge = memo(function StableBadge({ count }: { count: number }) {
  const rows = Array.from({ length: count })
  const style = { color: 'teal', rows: rows.length }
  return <span style={style}>{count}</span>
})
