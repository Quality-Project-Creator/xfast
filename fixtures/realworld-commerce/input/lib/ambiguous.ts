import { fetchFirst, fetchSecond } from "./api";

export async function loadSummary() {
  const first = await fetchFirst()
  console.log(first)
  const second = await fetchSecond()
  return second
}
