import Link from 'next/link';
import {
  Button, Group, Image, Flex, useMantineColorScheme, useComputedColorScheme,
  ActionIcon
} from '@mantine/core';
import { IconBrandGithub, IconMoon, IconSun } from '@tabler/icons-react';


export const HeaderMain = () => {
  const { setColorScheme } = useMantineColorScheme();
  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  return (
    <>
      <Group justify="space-between" h="100%" px="md">
        <Link href="/" >
          <Image
            height={48}
            w="auto"
            fit="contain"
            src='/logoHorisontal-1.png' />
        </Link>

        <Flex
          gap="md"
          justify="flex-end"
          align="flex-start"
          direction="row"
          wrap="wrap">
          <ActionIcon
            onClick={() => setColorScheme(computedColorScheme === 'light' ? 'dark' : 'light')}
            variant="default"
            size="lg"
            aria-label="Toggle color scheme"
          >{
              computedColorScheme === 'light' ? <IconSun /> : <IconMoon />
            }
          </ActionIcon>
          <Button leftSection={<IconBrandGithub size={20} />} variant="default">
            Github
          </Button>
          <Button autoContrast variant="filled" component={Link} href="/login">Login</Button>
          <Button autoContrast variant="outline" component={Link} href="/register">Register</Button>
        </Flex>
      </Group>
    </>
  )
};