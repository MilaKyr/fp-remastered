import Link from "next/link";
import { Image, ActionIcon, AppShell, useMantineColorScheme, Group, Container } from "@mantine/core";
import { IconSun, IconMoon } from "@tabler/icons-react";

const Header = () => {
  const { colorScheme, setColorScheme } = useMantineColorScheme();

  return (
    <AppShell.Header
    px={128}
    style={{ backgroundColor: '#191919',}}>
        <Group align="center" justify="space-between">
          <Link href={`/`} >
            <Image
              w="auto"
              fit="contain"
              src='/logoHorisontal-1.png' />
          </Link>
          <ActionIcon
            onClick={() => setColorScheme(colorScheme === 'dark' ? 'light' : 'dark')}
            variant="default"
            size="xl"
            aria-label="Toggle color scheme"
          >
            {colorScheme === 'light' ? <IconSun stroke={1.5} /> : <IconMoon stroke={1.5} />}
          </ActionIcon>
        </Group>
    </AppShell.Header>
  )
};

export default Header;