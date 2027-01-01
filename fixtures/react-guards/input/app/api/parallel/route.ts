export async function GET() {
  const userPromise = fetchUser()
  const configPromise = fetchConfig()
  const [user, config] = await Promise.all([userPromise, configPromise])
  return Response.json({ user, config })
}
