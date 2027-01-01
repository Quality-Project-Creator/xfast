export async function GET() {
  const session = await auth();
  const config = await fetchConfig();
  const data = await fetchReport(session.user.id);
  return Response.json({ data, config });
}
