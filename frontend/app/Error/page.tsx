'use client'

import Link from 'next/link'
import { Stack, Title, Image, useComputedColorScheme, ScrollArea } from '@mantine/core'

/**
 * Server Error page to redirect during SSO
 */
export default function ServerError() {
  // current color theme
  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  return (
    <main>
    <ScrollArea>
      <Stack pt={20} justify='center' align='center'>
        <Image alt="Server error" w="auto" src={computedColorScheme === "light" ? "/500-light.png" : "/500-dark.png"} />
        <Title>Oops...</Title>
        <Title order={2} size="xl">Something went wrong, but we're working on it!</Title>
        <Link aria-label="Return Home" href="/dashboard">Return Home</Link>
      </Stack>
    </ScrollArea>
    </main>
  )
}