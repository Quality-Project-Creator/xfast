export async function GET() {
  // xfast-expect: react.async.api_routes
  const session = await auth()
  const config = await fetchConfig()
  const data = await fetchReport(session.user.id)
  return Response.json({ data, config })
}
