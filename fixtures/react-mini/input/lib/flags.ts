import type { User } from './types'

export async function canSeeHero(user: User) {
  // xfast-expect: react.async.cheap_condition_before_await
  const heroEnabled = await getFlag('hero')
  if (heroEnabled && user.isOwner) return true
  return false
}
