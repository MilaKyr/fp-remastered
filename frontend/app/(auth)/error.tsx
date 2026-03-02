'use client'

import { useEffect } from 'react'
import { Button, Stack, Title, Image, Text, useComputedColorScheme } from '@mantine/core'
import { useColorScheme } from '@mantine/hooks'

export default function Error({
  error,
  reset,
}: {
  error: Error & { digest?: string }
  reset: () => void
}) {

  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  useEffect(() => {
    console.error(error)
  }, [error])

  return (
    <Stack pt={20} justify='center' align='center'>
      <Title>Oops...</Title>
      <Image w="auto" src={computedColorScheme === "light" ? "/500-light.png" : "/500-dark.png"} />
      <Text size="xl">Something went wrong, but we're working on it!</Text>
      <Button
        onClick={
          () => reset()
        }
      >
        Try again
      </Button>
    </Stack>
  )
}