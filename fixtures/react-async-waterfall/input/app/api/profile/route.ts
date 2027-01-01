export async function GET() {
  // xfast-expect: react.async.dependencies
  const [user, config] = await Promise.all([fetchUser(), fetchConfig()])
  const profile = await fetchProfile(user.id)
  return Response.json({ profile, config })
}
