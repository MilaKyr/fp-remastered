'use client'

import Link from 'next/link'
import { Container, Stack, Title, Image, Text } from '@mantine/core'
import { useColorScheme } from '@mantine/hooks';

export default function ServerError() {

  const theme = useColorScheme();

  return (
    <Container>
      <Stack pt={20} justify='center' align='center'>
        <Title>Oops...</Title>
        <Image src={theme === "light" ? "/500-light.png" : "/500-dark.png"} />
        <Text size="xl">Something went wrong, but we're working on it!</Text>
        <Link href="/dashboard">Return Home</Link>
      </Stack>
    </Container>
  )
}