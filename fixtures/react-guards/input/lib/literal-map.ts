const LOADERS: Record<string, () => Promise<unknown>> = {
  a: () => import('./a'),
  b: () => import('./b'),
}

export const load = (key: string) => LOADERS[key]()
