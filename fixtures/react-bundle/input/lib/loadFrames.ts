export async function loadFrames(name: string) {
  // xfast-expect: react.bundle.analyzable_paths
  const mod = await import(`./frames/${name}.js`)
  return mod.frames
}
