'use client'

import Link from 'next/link'
import { Container, Stack, Title, Image, Text, useComputedColorScheme } from '@mantine/core'

export default function NotFound() {

  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  return (
    <main>
      <NotFound />
    </main>
  )
}