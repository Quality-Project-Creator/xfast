'use client'

import { useState } from 'react'

export function Header() {
  const [open, setOpen] = useState(false)
  return <header onClick={() => setOpen(!open)}>{open ? 'menu' : 'xfast'}</header>
}
