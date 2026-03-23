import React from 'react';
import { IconSettings, IconUserCircle, IconCircleKey, IconChevronRight } from '@tabler/icons-react';
import { UserButton } from '@/app/components/buttons/UserButton';
import { DashboardUser } from '@/app/components/dashboard/types';
import {
  AppShell, Group, Divider, UnstyledButton,
  Box,
  ScrollArea,
  Collapse
} from '@mantine/core';
import { useHover } from '@mantine/hooks';
import { useRouter, usePathname } from 'next/navigation';
import { IconType } from "react-icons/lib";
import { OnboardingTour } from '@gfazioli/mantine-onboarding-tour';

// Props for user's navabr
interface Props {
  user: DashboardUser,
  onLogout: () => void,
  started: boolean,
  toggleBurger: () => void
}

/**
 * Nested link 
 * @param selected name of the selected button
 * @param link link object with label and link
 * @param onboardingStep step of the onboarding process
 * @param onClick function to be called when button is clicked
 */
const NestedLink = (props: {
  selected: string,
  link: { label: string; link: string }
  onboardingStep: string,
  onClick: () => void
}) => {
  // indicator is user's mouse is on hover
  const { hovered, ref } = useHover();
  // background color based on the selected button
  const bckgColor = props.selected === props.link.label.toLocaleLowerCase() ? '#05040456' : hovered ? '#07040128' : 'transparent';
  return (
    <OnboardingTour.Target id={props.onboardingStep}>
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
    </OnboardingTour.Target>
  )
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
  onboardingId: string,
  buttonName: string,
  selected: string,
  Icon: IconType,
  hovered: boolean,
  setSelected: (name: string) => void,
  link: string,
  hasLinks: boolean,
  toggleBurger: () => void,
  links: { label: string; link: string, selected: number, onboardingStep: string }[]
},) => {
  // path name
  const pathname = usePathname();
  // checks if the pathanme is nested
  const [isNested, _] = React.useState<boolean>(pathname?.split("/").length >= 3);
  // use router for redirection
  const router = useRouter();
  // indicator is mouse is over the element
  const { hovered, ref } = useHover();
  // button's icon
  const Icon = props.Icon;
  // if sublinks, if present, should be open 
  const [opened, setOpened] = React.useState(false);
  // background color
  const bckgColor = props.hasLinks ? 'transparent' : props.selected === props.buttonName.toLocaleLowerCase() ? '#07040156' : hovered ? '#07040128' : 'transparent';

  // nested links
  const items = (props.hasLinks ? props.links : []).map((link) => (
    <NestedLink
      onboardingStep={link.onboardingStep}
      key={link.label}
      selected={props.selected}
      link={link} onClick={() => {
        props.setSelected(link.label.toLocaleLowerCase());
        router.push(link.link);
        props.toggleBurger();
      }} />
  ));

  // on button click, user is redirected to the link associated with it,
  // unless button has a sublink, then they are open
  const onClick = () => {
    if (props.hasLinks) {
      setOpened((o) => !o);
    } else {
      props.setSelected(props.buttonName.toLocaleLowerCase());
      router.push(props.link);
      props.toggleBurger();
    }
  }

  return (
    <>
      <OnboardingTour.Target id={props.onboardingId}>
        <UnstyledButton
          ref={ref}
          onClick={onClick}
          h={35}
          w={'100%'}
          style={{ borderRadius: 5, backgroundColor: bckgColor }}>
          <Group justify="space-between" gap={0} pl={12}>
            <Box style={{ display: 'flex', alignItems: 'center' }}>
              <Icon size={18} aria-label={props.buttonName} />
              <Box ml="md">{props.buttonName}</Box>
            </Box>
            {props.hasLinks && (
              <IconChevronRight
                aria-label='Chevron'
                size={16}
                className={'transition: transform 200ms ease'}
                stroke={1.5}
                style={{ transform: opened ? 'rotate(-90deg)' : 'none' }}
              />
            )}
          </Group>
        </UnstyledButton>
      </OnboardingTour.Target>
      {props.hasLinks && (
        <Collapse in={(isNested || opened)}>
          {items}
        </Collapse>
      )}

    </>
  )
}

/**
 * Navbar in user's dashboard
 * @param props user's information
 * @returns 
 */
const Navbar = (props: Props) => {
  // current pathname
  const pathname = usePathname();
  // selected navbar button
  const [selected, setSelected] = React.useState(pathname?.split("/").at(-1) || 'profiles');


  return (
    <AppShell.Navbar>
      <AppShell.Section>
        <Divider />
        <UserButton
          onLogout={props.onLogout}
          user={props.user} />
      </AppShell.Section>
      <Divider />
      <AppShell.Section
        grow component={ScrollArea} style={{ overflow: props.started ? 'initial' : 'hidden', paddingTop: 30, paddingLeft: 10, paddingRight: 10 }}>
        <NavbarButton
          toggleBurger={props.toggleBurger}
          onboardingId={'step-1'}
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
          toggleBurger={props.toggleBurger}
          onboardingId={'step-3'}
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
          toggleBurger={props.toggleBurger}
          onboardingId={'step-4'}
          hovered
          selected={selected}
          setSelected={setSelected}
          link={'/dashboard/settings'}
          hasLinks={true}
          links={[
            { label: 'Account', link: '/dashboard/settings/account', selected: 4, onboardingStep: 'step-5' },
            { label: 'Security', link: '/dashboard/settings/security', selected: 5, onboardingStep: 'step-6' },
          ]}
          buttonName='Settings'
          Icon={IconSettings}
        />
      </AppShell.Section>
    </AppShell.Navbar>
  )
}

export default Navbar;