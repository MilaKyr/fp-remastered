import React from 'react';
import { IconSettings, IconUserCircle, IconCircleKey, IconChevronRight } from '@tabler/icons-react';
import { UserButton } from '@/app/components/buttons/UserButton';
import { DashboardUser } from '@/app/components/dashboard/types';
import {
  AppShell, Group, Divider, UnstyledButton,
  Box,
  ScrollArea, useMantineColorScheme,
  Collapse
} from '@mantine/core';
import { useHover } from '@mantine/hooks';
import { useRouter, usePathname } from 'next/navigation';
import { IconType } from "react-icons/lib";

interface Props {
  user: DashboardUser,
  onLogout: () => void
}

const NestedLink = (
  props: {
    selected: string,
    link: { label: string; link: string }
    onClick: () => void
  }) => {
  const { hovered, ref } = useHover();

  const bckgColor = props.selected === props.link.label.toLocaleLowerCase() ? '#05040456' : hovered ? '#07040128' : 'transparent';
  return (
    <UnstyledButton
      style={{ borderRadius: 5, alignItems: 'center', backgroundColor: bckgColor, paddingLeft: 34 }}
      ref={ref}
      h={35}
      w={'100%'}
      key={props.link.label}
      onClick={props.onClick}
    >
      {props.link.label}
    </UnstyledButton>
  )
}

const NavbarButton = (props: {
  buttonName: string,
  selected: string,
  Icon: IconType,
  hovered: boolean,
  setSelected: (name: string) => void,
  link: string,
  hasLinks: boolean,
  links: { label: string; link: string, selected: number }[]
},) => {
  const pathname = usePathname();
  const [isNested, _] = React.useState<boolean>(pathname.split("/").length >= 3);
  const router = useRouter();
  const { hovered, ref } = useHover();
  const { colorScheme } = useMantineColorScheme();
  const Icon = props.Icon;
  const [opened, setOpened] = React.useState(false);
  const bckgColor = props.hasLinks ? 'transparent' : props.selected === props.buttonName.toLocaleLowerCase() ? '#07040156' : hovered ? '#07040128' : 'transparent';


  const items = (props.hasLinks ? props.links : []).map((link) => (
    <NestedLink
      key={link.label}
      selected={props.selected}
      link={link} onClick={() => {
        props.setSelected(link.label.toLocaleLowerCase());
        router.push(link.link);
      }} />
  ));

  const onClick = () => {
    if (props.hasLinks) {
      setOpened((o) => !o);
    } else {
      props.setSelected(props.buttonName.toLocaleLowerCase());
      router.push(props.link);
    }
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
            <Icon size={18} />
            <Box ml="md">{props.buttonName}</Box>
          </Box>
          {props.hasLinks && (
            <IconChevronRight
              size={16}
              className={'transition: transform 200ms ease'}
              stroke={1.5}
              style={{ transform: opened ? 'rotate(-90deg)' : 'none' }}
            />
          )}
        </Group>
      </UnstyledButton>
      {props.hasLinks && (
        <Collapse in={(isNested || opened)}>
          {items}
        </Collapse>
      )}
    </>
  )
}

const Navbar = (props: Props) => {
  const pathname = usePathname();
  const [selected, setSelected] = React.useState(pathname.split("/").at(-1) || 'profiles');


  return (
    <AppShell.Navbar>
      <AppShell.Section grow component={ScrollArea} style={{ paddingTop: 30, paddingLeft: 10, paddingRight: 10 }}>
        <NavbarButton
          selected={selected}
          setSelected={setSelected}
          hasLinks={false}
          links={[]}
          link='/dashboard'
          hovered
          buttonName='Profiles'
          Icon={IconUserCircle}
        />

        <NavbarButton
          selected={selected}
          setSelected={setSelected}
          hovered
          hasLinks={false}
          links={[]}
          link='/dashboard/consents'
          buttonName='Consents'
          Icon={IconCircleKey}
        />

        <NavbarButton
          hovered
          selected={selected}
          setSelected={setSelected}
          link={'/dashboard/settings'}
          hasLinks={true}
          links={[
            { label: 'My account', link: '/dashboard/settings/account', selected: 4 },
            { label: 'Security', link: '/dashboard/settings/security', selected: 5 },
            // {label: 'Single-Sign On', link: '/dashboard/settings/sso', selected: 6},
          ]}
          buttonName='Settings'
          Icon={IconSettings}
        />

      </AppShell.Section>


      <AppShell.Section>
        <Divider />
        <UserButton
          onLogout={props.onLogout}
          user={props.user} />
      </AppShell.Section>
    </AppShell.Navbar>
  )
}

export default Navbar;