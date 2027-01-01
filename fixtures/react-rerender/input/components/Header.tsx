import { useMemo } from 'react'

export function Header({ user, notifications }: Props) {
  // xfast-expect: react.rerender.simple_expression_in_memo
  const isLoading = useMemo(
    () => user.isLoading || notifications.isLoading,
    [user.isLoading, notifications.isLoading]
  )
  if (isLoading) return <Skeleton />
  return <Nav user={user} />
}
