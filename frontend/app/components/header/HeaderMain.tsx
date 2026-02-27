'use client'
import Link from 'next/link';
import {
  Button, Group, Image, useMantineColorScheme, useComputedColorScheme,
  ActionIcon
} from '@mantine/core';
import { IconBrandGithub, IconMoon, IconSun } from '@tabler/icons-react';
import { Header } from './Header';


export const HeaderMain = () => {
  const { setColorScheme } = useMantineColorScheme();
  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  return (
    <Header >
      <Group align="center" justify="space-between">

        <Group align="center" justify="center">
          <Link href="/" >
            <Image
              w="auto"
              fit="contain"
              src='/logoHorisontal-1.png' />
          </Link>
        </Group>

        <Group gap={32}>
          <Group align="center"
            wrap="wrap">

            <ActionIcon
              onClick={() => setColorScheme(computedColorScheme === 'light' ? 'dark' : 'light')}
              variant="default"
              size="xl"
              aria-label="Toggle color scheme"
            >{
                computedColorScheme === 'light' ? <IconSun /> : <IconMoon />
              }
            </ActionIcon>
            <Button size="md" leftSection={<IconBrandGithub size={20} />} variant="default">
              Github
            </Button>
          </Group>
          <Group gap={6}>
          <Group align="center">
            <Button size="md" autoContrast variant="filled" component={Link} href="/login">Log in</Button>
            <Button size="md" autoContrast variant="outline" component={Link} href="/register">Sign up</Button>
          </Group>
              <Button size="md" autoContrast variant="subtle" component={Link} href="/business/login">Business</Button>
          </Group>
        </Group>
      </Group>
    </Header>
  )
};