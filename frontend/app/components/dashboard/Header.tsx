import { AppShell, Burger, Group } from "@mantine/core";
import { NooneLogo, NooneLogoMini } from "../Logo";
import { ThemeColorIcon } from "../buttons/ThemeColorIcon";
import Link from "next/link";
import { useViewportSize } from "@mantine/hooks";

const Header = (props: {opened: boolean, toggle: () => void}) => {
   const { height, width } = useViewportSize();
  return (
    <AppShell.Header
      px={{xs: 10, sm: 30, md: 128, lg: 128, xl: 128}}
      style={{ backgroundColor: '#191919' }}>
      <Group align="center" justify="space-between" role="banner" visibleFrom="sm">
        <Link aria-label="Go to main page" href={"/"} >
          <NooneLogo aria-label="Noone.click logo"  />
        </Link>
        <Link aria-label="Go to main page" href={"/"} >
          <NooneLogo aria-label="Noone.click logo" visibleFrom="sm" />
          <NooneLogoMini aria-label="Noone.click logo" hiddenFrom="sm" size={56} />
        </Link>
        <ThemeColorIcon />
      </Group>

       <Group px={10} pt={10} align="center" justify="space-between" role="banner" hiddenFrom="sm">
        <Burger color="white" opened={props.opened} onClick={props.toggle} aria-label="Toggle navigation" />
        <Link aria-label="Go to main page" href={"/"} >
          <NooneLogoMini aria-label="Noone.click logo" size={68} />
        </Link>
        <ThemeColorIcon />
      </Group>

    </AppShell.Header>
  )
};

export default Header;