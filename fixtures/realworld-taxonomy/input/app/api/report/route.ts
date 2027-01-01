export async function GET() {
  const session = await auth();
  if (!session?.user) return new Response(null, { status: 401 });
  const plan = await getUserSubscriptionPlan(session.user.id);
  const report = await fetchReport(session.user.id, plan.id);
  return Response.json({ report });
}
