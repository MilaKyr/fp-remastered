import { AppShell, Group } from "@mantine/core";
import { NooneLogo } from "../Logo";
import { ThemeColorIcon } from "../buttons/ThemeColorIcon";

const Header = () => {
  return (
    <AppShell.Header
      px={128}
      style={{ backgroundColor: '#191919' }}>
      <Group align="center" justify="space-between">
        <NooneLogo />
        <ThemeColorIcon />
      </Group>
    </AppShell.Header>
  )
};

export default Header;