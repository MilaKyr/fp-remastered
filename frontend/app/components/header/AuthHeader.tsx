
import Link from 'next/link';
import { Button, Group, Image, } from '@mantine/core';

interface authHeaderOption {
  button: {
    name: string;
    link: string,
  }
}

export const AuthHeader = (props: authHeaderOption) => (
  <Group
    h={150}
    justify="space-around"
    px="md"
    style={{ backgroundColor: '#191919' }}
  >
    <Link href="/" >
      <Image
        w="auto"
        fit="contain"
        src='/logoHorisontal-1.png' />
    </Link>
    <Button variant="filled" size="lg" component={Link} href={props.button.link}>{props.button.name}</Button>
  </Group>

);