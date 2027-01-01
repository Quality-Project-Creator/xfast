export async function GET() {
  const session = await auth();
  const posts = await db.post.findMany({ where: { authorId: session.user.id } });
  return Response.json({ posts });
}

export async function POST(req: Request) {
  const session = await auth();
  if (!session?.user) return new Response(null, { status: 401 });
  const plan = await getUserSubscriptionPlan(session.user.id);
  if (!plan?.isPro) return new Response(null, { status: 403 });
  const count = await db.post.count({ where: { authorId: session.user.id } });
  if (count >= 3) return new Response(null, { status: 403 });
  const body = await req.json();
  const post = await db.post.create({ data: { title: body.title, authorId: session.user.id } });
  return Response.json({ post });
}
