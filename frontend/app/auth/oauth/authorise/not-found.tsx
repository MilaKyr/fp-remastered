import Link from 'next/link'
import { Container, Stack, Title, Image, Text } from '@mantine/core'

export default function NotFound() {

  return (
    <Container>
      <Stack pt={20} justify='center' align='center'>
        <Title>Not Found</Title>
        <Image w="auto" src={"/manfredsteger-pixel-cells-3974187_1280.png"} />
        <Text size="xl">Could not find requested resource</Text>
        <Link href="/">Return Home</Link>
      </Stack>
    </Container>
  )
}