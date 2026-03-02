'use client'
import Link from 'next/link';
import {
  Button, Group,
  Burger,
  Divider,
  Menu,
} from '@mantine/core';
import { IconBrandGithub, IconLogin2, IconTie, IconUserPlus } from '@tabler/icons-react';
import { Header } from './Header';
import { useDisclosure } from '@mantine/hooks';
import { NooneLogo, NooneLogoMini } from '../Logo';
import { ThemeColorIcon } from '../buttons/ThemeColorIcon';

export const HeaderMain = (props: { loggedIn: boolean }) => {
  const [opened, { toggle }] = useDisclosure();

  return (
    <Header >
      <Group justify='space-between' hiddenFrom='sm' px={20} my={10}>
        <Link href="/">
          <NooneLogoMini hiddenFrom='sm' size={56} />
        </Link>
        <Group>
          <ThemeColorIcon />
          <Menu shadow="md" width={200}>
            <Menu.Target>
              <Burger
                opened={opened}
                onClick={toggle}
                hiddenFrom="sm"
                size="sm"
              />
            </Menu.Target>
            <Menu.Dropdown>

              <Menu.Item leftSection={<IconTie size={14} />}>
                <a href={"/business/login"}>Business</a>
              </Menu.Item>
              {props.loggedIn ? (
                <>
                  <Menu.Item leftSection={<IconLogin2 size={14} />}>
                    <a href={"/login"}>Login</a>
                  </Menu.Item>
                  <Menu.Item leftSection={<IconUserPlus size={14} />}>
                    <a href={"/register"}>Sign up</a>
                  </Menu.Item>
                </>) : (
                <Menu.Item leftSection={<IconLogin2 size={14} />}>
                  <a href={"/dashboard"}>Dashboard</a>
                </Menu.Item>
              )}

              <Divider />
              <Menu.Item leftSection={<IconBrandGithub size={14} />}>
                <a href={"/"}>Github</a>
              </Menu.Item>
            </Menu.Dropdown>
          </Menu>
        </Group>
      </Group>


      <Group px={128} visibleFrom='sm' justify='space-between'>
        <Link href="/" >
          <NooneLogo visibleFrom='sm' />
        </Link>

        <Group align="center" justify="space-between">
          <Group align="center" justify="center">
          </Group>

          <Group gap={32}>
            <Group align="center"
              wrap="wrap">
              <ThemeColorIcon />
              <Button size="md" leftSection={<IconBrandGithub size={20} />} variant="default">
                Github
              </Button>
            </Group>
            <Group gap={6}>
              {props.loggedIn ? (
                <Button size="md" autoContrast variant="filled" component={Link} href="/dashboard">Dashboard</Button>
              ) : (
                <Group align="center">
                  <Button size="md" autoContrast variant="filled" component={Link} href="/login">Log in</Button>
                  <Button size="md" autoContrast variant="outline" component={Link} href="/register">Sign up</Button>
                </Group>
              )}
              <Button size="md" autoContrast variant="subtle" component={Link} href="/business/login">Business</Button>
            </Group>

          </Group>

        </Group>
      </Group>



    </Header>
  )
};