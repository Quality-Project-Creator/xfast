import fs from 'node:fs/promises'
import path from 'node:path'

export async function GET(request: Request) {
  const fileName = new URL(request.url).searchParams.get('f') ?? 'index.json'
  // xfast-expect: react.bundle.analyzable_paths
  const buf = await fs.readFile(path.join(process.cwd(), 'data', fileName))
  return new Response(buf)
}
