import { Stack, Text, Group } from "@mantine/core";
import { IconCopyright } from "@tabler/icons-react";
import { NooneLogoMini } from "../Logo";

export const Footer = () => {
    const year = new Date().getFullYear();
    return (
        <footer>
            <Stack pb={20} px={64} justify="center" align="center">
                <NooneLogoMini size={26} visibleFrom="sm" aria-label="Logo Noone.click"/>
                <Group gap={2} align="center" justify="center">
                    <Group gap={2}>
                        <IconCopyright size={16} aria-label="Copyright"/><Text size="sm">{year} Noone.click.</Text>
                    </Group>
                    <Text size="xs">This is a final project application developed for submission purposes at University of London</Text>
                </Group>

            </Stack>
        </footer>
    )
}