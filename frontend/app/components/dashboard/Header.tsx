import { AppShell, Burger, Group } from "@mantine/core";
import { NooneLogo, NooneLogoMini } from "../Logo";
import { ThemeColorIcon } from "../buttons/ThemeColorIcon";
import Link from "next/link";

/**
 * Renders the header in user's dashboard
 * @param opened indicator if burger menu should be opened 
 * @param toggle opens / closes burger menu
 */
const Header = (props: {opened: boolean, toggle: () => void}) => {
  return (
    <AppShell.Header
      px={{xs: 10, sm: 30, md: 128, lg: 128, xl: 128}}
      style={{ backgroundColor: '#191919' }}>
      <Group align="center" justify="space-between" role="banner" visibleFrom="sm">
        <Link aria-label="Go to main page" href={"/"} >
          <NooneLogo aria-label="Noone.click logo"  />
        </Link>
        <ThemeColorIcon />
      </Group>

       <Group px={10} pt={10} align="center" justify="space-between" role="banner" hiddenFrom="sm">
        <Burger color="white" opened={props.opened} onClick={props.toggle} aria-label="Toggle navigation" />
        <Link aria-label="Go to main page" href={"/"} >
          <NooneLogoMini aria-label="Noone.click logo mini" size={68} />
        </Link>
        <ThemeColorIcon />
      </Group>

    </AppShell.Header>
  )
};

export default Header;