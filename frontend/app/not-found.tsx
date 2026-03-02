'use client'

import Link from 'next/link'
import { Container, Stack, Title, Image, Text, useComputedColorScheme } from '@mantine/core'

export default function NotFound() {

  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  return (
    <Container>
      <Stack pt={20} justify='center' align='center'>
        <Title>Not Found</Title>
        <Image w={"auto"} src={computedColorScheme === "light" ? "/404-light.png" : "/404-dark.png"} />
        <Text size="xl">Could not find requested resource</Text>
        <Link href="/">Return Home</Link>
      </Stack>
    </Container>
  )
}