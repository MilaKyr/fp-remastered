'use client'

import { useEffect } from 'react'
import { Button, Stack, Title, Image, Text } from '@mantine/core'
import { useColorScheme } from '@mantine/hooks'

export default function Error({
  error,
  reset,
}: {
  error: Error & { digest?: string }
  reset: () => void
}) {

  const theme = useColorScheme();

  useEffect(() => {
    console.error(error)
  }, [error])

  return (
    <Stack pt={20} justify='center' align='center'>
      <Title>Oops...</Title>
      <Image w="auto" src={theme === "light" ? "/500-light.png" : "/500-dark.png"} />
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