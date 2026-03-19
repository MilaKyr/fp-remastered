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

interface Props {
  client?: Client | undefined,
  onLogout?: () => void
}



const NavbarButton = (props: {
  buttonName: string,
  selected: boolean,
  Icon: IconType,
  hovered: boolean,
  setSelected: (name: string) => void,
  link: string,
},) => {
  const router = useRouter();
  const { hovered, ref } = useHover();
  const Icon = props.Icon;
  const bckgColor = props.selected ? '#07040156' : hovered ? '#07040128' : 'transparent';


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
            <Icon size={18} aria-label={`${props.buttonName}`}/>
            <Box ml="md">{props.buttonName}</Box>
          </Box>
        </Group>
      </UnstyledButton>
    </>
  )
}

const Navbar = (props: Props) => {
  const pathname = usePathname();
  const [selected, setSelected] = React.useState(pathname.split("/").at(-1));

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
          selected={selected === "dashboard"}
          setSelected={setSelected}
          link='/business/dashboard'
          hovered
          buttonName='Home'
          Icon={IconCircleKey}
        />

        <NavbarButton
          selected={selected === "authorisation"}
          setSelected={setSelected}
          hovered
          link='/business/dashboard/authorisation'
          buttonName='Authorisation'
          Icon={IconShieldLock}
        />

        <NavbarButton
          hovered
          selected={selected === "api"}
          setSelected={setSelected}
          link='/business/dashboard/api'
          buttonName='API documentation'
          Icon={IconApi}
        />

        <NavbarButton
          hovered
          selected={selected === "settings"}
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