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

/**
 * Header on the index page
 * @param loggedIn indicator if user is logged in.
 * If user is logged in, renders the Dashboard button
 */
export const HeaderMain = (props: { loggedIn: boolean }) => {
  // should be burger menu be open
  const [opened, { toggle }] = useDisclosure();

  return (
    <Header >
      <Group justify='space-between' hiddenFrom='sm' px={20} my={10}>
        <Link href="/">
          <NooneLogoMini hiddenFrom='sm' aria-label="Logo Noone.click" size={56} />
        </Link>
        <Group>
          <ThemeColorIcon />
          <Menu shadow="md" width={200} aria-label="Main menu">
            <Menu.Target>
              <Burger
                aria-label='Header menu'
                opened={opened}
                onClick={toggle}
                hiddenFrom="sm"
                size="sm"
              />
            </Menu.Target>
            <Menu.Dropdown>


              {props.loggedIn ? (
                <>
                  <Menu.Item leftSection={<IconLogin2 size={14} aria-label="Login icon" />} component='a' href="/login">
                    Login
                  </Menu.Item>
                  <Menu.Item leftSection={<IconUserPlus size={14} aria-label="Sign up" />} component='a' href="/register">
                    Sign up
                  </Menu.Item>
                </>) : (
                <Menu.Item leftSection={<IconLogin2 size={14} aria-label="Back to dashboard" />} component='a' href="/dashboard">
                  Dashboard
                </Menu.Item>
              )}
              <Divider />
              <Menu.Item leftSection={<IconTie size={14} />} component='a' href="/business/login">
                Business
              </Menu.Item>
              <Divider />
              <Menu.Item leftSection={<IconBrandGithub size={14} />} component='a' href="/">
                Github
              </Menu.Item>
            </Menu.Dropdown>
          </Menu>
        </Group>
      </Group>

      <Group px={128} visibleFrom='sm' justify='space-between' aria-label='visible-from-sm'>
        <Link href="/" >
          <NooneLogo visibleFrom='sm' aria-label="Logo Noone.click" />
        </Link>

        <Group align="center" justify="space-between">
          <Group align="center" justify="center">
          </Group>
          <Group gap={32}>
            <Group align="center"
              wrap="wrap">
              <ThemeColorIcon />
              <Button size="md" leftSection={<IconBrandGithub size={20} aria-label="Github logo" />} component={Link} href="/" variant="default">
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