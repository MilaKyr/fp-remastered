import { AppShell, Group } from "@mantine/core";
import { NooneLogo } from "../Logo";
import { ThemeColorIcon } from "../buttons/ThemeColorIcon";
import Link from "next/link";

const Header = () => {
  return (
    <AppShell.Header
      px={128}
      style={{ backgroundColor: '#191919' }}>
      <Group align="center" justify="space-between">
        <Link href={"/"}>
          <NooneLogo />
        </Link>
        <ThemeColorIcon />
      </Group>
    </AppShell.Header>
  )
};

export default Header;