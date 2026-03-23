import { Group, Button, Burger } from "@mantine/core"
import { Header } from "./Header"
import Link from "next/link"
import { usePathname } from "next/navigation";
import { NooneLogo, NooneLogoMini } from "../Logo";
import { useDisclosure } from "@mantine/hooks";
import { ThemeColorIcon } from "../buttons/ThemeColorIcon";

/**
 * Authorisation header
 * Handles mobile and desktop versions
 */
export const AuthHeader = () => {
    // defined if menu should be opened
    const [opened, { toggle }] = useDisclosure();
    // current path
    const path = usePathname();

    // link to the other button. If current page is login, then the other button is to register; and vice-versa
    // works both for users and RPs
    const otherHref = path.includes("/business") ? (path.endsWith("login") ?
        "/business/register" : "/business/login") : path.endsWith("login") ? "/register" : "/login";
    return (
        <Header >
            <Group px={20} my={10} justify="space-between" hiddenFrom="sm">
                <Link href="/" >
                    <NooneLogoMini hiddenFrom='sm' size={56} aria-label="Noon.click logo" />
                </Link>
                <Group>
                    <ThemeColorIcon />
                    <Button
                        variant="outline"
                        component={Link}
                        href={otherHref}>
                        {path.endsWith("login") ? "Sign up" : "Log in"}
                    </Button>
                </Group>
            </Group>

            <Group px={128} align="center" justify="space-between" visibleFrom="sm">
                <Burger
                    opened={opened}
                    onClick={toggle}
                    hiddenFrom="sm"
                    size="sm"
                />
                <Link href="/" >
                    <NooneLogo aria-label="Noon.click logo" />
                </Link>
                <Group>
                    <ThemeColorIcon />
                    <Button
                        variant="outline"
                        size="md"
                        component={Link}
                        href={otherHref}>
                        {path.endsWith("login") ? "Sign up" : "Log in"}
                    </Button>
                </Group>
            </Group>
        </Header>
    )
}