const configPromise = fetchConfig()

export async function loadBoth(user: User) {
  if (!user.isOwner) return null
  const [flag, config] = await Promise.all([getFlag('hero'), configPromise])
  return { flag, config }
}
