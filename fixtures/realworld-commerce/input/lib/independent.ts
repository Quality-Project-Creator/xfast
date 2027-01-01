import { fetchUser } from "./api";

export async function loadDashboard(userId: string) {
  const user = await fetchUser(userId)
  const posts = await fetchPosts()
  const comments = await fetchComments()
  return { user, posts, comments }
}
