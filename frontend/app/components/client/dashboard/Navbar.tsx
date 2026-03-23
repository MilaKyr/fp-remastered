import React from 'react';
import { IconSettings, IconCircleKey, IconLogout, IconShieldLock, IconApi } from '@tabler/icons-react';
import {
  AppShell, Group, Divider, UnstyledButton, Text,
  Box,
  ScrollArea,
  Avatar,
  Tooltip,
  ActionIcon
} from '@mantine/core';
import { useHover } from '@mantine/hooks';
import { useRouter, usePathname } from 'next/navigation';
import { IconType } from "react-icons/lib";
import { base64Image } from '../../utils';
import { Client } from '@/app/business/types';

// Client information
interface Props {
  client?: Client | undefined,
  onLogout?: () => void
}


/**
 * Navbar button
 * @param buttonName name to display on the button
 * @param selected name of selected button
 * @param Icon button's icon
 * @param setSelected function to call when user click on the button
 * @param link redirection link
 * @returns 
 */
const NavbarButton = (props: {
  buttonName: string,
  selected: string,
  Icon: IconType,
  setSelected: (name: string) => void,
  link: string,
},) => {
  // use router for redirection
  const router = useRouter();
  // check if currently mouse is over the element
  const { hovered, ref } = useHover();
  // navbar button icon
  const Icon = props.Icon;
  // backendground based on the selected button
  const bckgColor = props.selected === props.buttonName.toLocaleLowerCase() ? '#07040156' : hovered ? '#07040128' : 'transparent';

  // redirect user on button click
  const onClick = () => {
    props.setSelected(props.buttonName.toLocaleLowerCase());
    router.push(props.link);
  }

  return (
    <>
      <UnstyledButton
        ref={ref}
        onClick={onClick}
        h={35}
        w={'100%'}
        style={{ borderRadius: 5, backgroundColor: bckgColor }}>
        <Group justify="space-between" gap={0} pl={12}>
          <Box style={{ display: 'flex', alignItems: 'center' }}>
            <Icon size={18} aria-label={`${props.buttonName}`} />
            <Box ml="md">{props.buttonName}</Box>
          </Box>
        </Group>
      </UnstyledButton>
    </>
  )
}

/**
 * Navbar element in RP's dashbaord
 * @param props object contaning client and logout function
 * @returns 
 */
const Navbar = (props: Props) => {
  // current path name
  const pathname = usePathname();
  // currently selected button
  const [selected, setSelected] = React.useState(pathname.split("/").at(-1) || 'home');


  return (
    <AppShell.Navbar>
      <AppShell.Section>
        <Group justify='space-between' px={15} py={5}>
          <Group>
            <Avatar
              alt="Company logo"
              name={props.client?.name}
              radius="xl"
              src={props.client?.logo && base64Image(props.client?.logo)}
            />
            <Text size="sm" fw={500}>{props.client?.name}</Text>
          </Group>
          <Tooltip label="Logout">
            <ActionIcon onClick={props.onLogout}
              m={10}
              variant="transparent">
              <IconLogout size={18} color={'#c92a2a'} aria-label="Logout icon" />
            </ActionIcon>
          </Tooltip>
        </Group>
        <Divider />
      </AppShell.Section>

      <AppShell.Section grow component={ScrollArea} style={{ paddingTop: 30, paddingLeft: 10, paddingRight: 10 }}>
        <NavbarButton
          selected={selected}
          setSelected={setSelected}
          link='/business/dashboard'
          buttonName='Home'
          Icon={IconCircleKey}
        />

        <NavbarButton
          selected={selected}
          setSelected={setSelected}
          link='/business/dashboard/authorisation'
          buttonName='Authorisation'
          Icon={IconShieldLock}
        />

        <NavbarButton
          selected={selected}
          setSelected={setSelected}
          link='/business/dashboard/api'
          buttonName='API documentation'
          Icon={IconApi}
        />

        <NavbarButton
          selected={selected}
          setSelected={setSelected}
          link='/business/dashboard/settings'
          buttonName='Settings'
          Icon={IconSettings}
        />
      </AppShell.Section>
    </AppShell.Navbar>
  )
}

export default Navbar;