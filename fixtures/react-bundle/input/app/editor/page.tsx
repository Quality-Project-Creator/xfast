'use client'

// xfast-expect: react.bundle.dynamic_imports
import * as monaco from 'monaco-editor'

export default function EditorPage() {
  return <div data-lang="ts">{typeof monaco}</div>
}
