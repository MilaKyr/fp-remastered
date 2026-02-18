import Link from 'next/link'
import { Container, Stack, Title, Image, Text } from '@mantine/core'
import { useColorScheme } from '@mantine/hooks';

export const NotFound = () => {

  const theme = useColorScheme();

  return (
    <Container>
      <Stack pt={20} justify='center' align='center'>
        <Title>Not Found</Title>
        <Image w="auto" src={theme === 'light' ? "/404-light.png" : "404-dark.png"} />
        <Text size="xl">Could not find requested resource</Text>
        <Link href="/dashboard">Return Home</Link>
      </Stack>
    </Container>
  )
}