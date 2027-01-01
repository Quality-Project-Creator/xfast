export async function loadProfile(userId: string, isGuest: boolean) {
  // xfast-expect: react.async.defer_await
  const profile = await fetchProfile(userId)
  if (isGuest) return { name: 'guest' }
  return profile
}
