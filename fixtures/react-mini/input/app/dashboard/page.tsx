export default async function Dashboard() {
  // xfast-expect: react.async.parallel
  const user = await fetchUser()
  const posts = await fetchPosts()
  const comments = await fetchComments()
  return <DashboardView user={user} posts={posts} comments={comments} />
}
