import Link from 'next/link'
import { Container, Stack, Title, Image, Text, useComputedColorScheme } from '@mantine/core'

/**
 * Not found component
 * @returns 
 */
export const NotFound = () => {

  // current color theme
  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  return (
    <Container>
      <Stack pt={20} justify='center' align='center'>
        <Title>Not Found</Title>
        <Title order={2} size="xl">Could not find requested resource</Title>
        <Image alt="Page not found" w="auto" src={computedColorScheme === 'light' ? "/404-light.png" : "404-dark.png"} />
        <Link aria-label="Return Home" href="/dashboard">Return Home</Link>
      </Stack>
    </Container>
  )
}