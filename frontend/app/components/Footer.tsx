import { Stack, Image, Divider, Text, Group, Space } from "@mantine/core";
import { IconCopyright } from "@tabler/icons-react";

export const Footer = (props: { fixed?: boolean }) => {

    const year = new Date().getFullYear();

    return (
        <footer>
            <Stack gap={32} py={80} px={64} justify="center" align="center">
                <Image w="auto" src="/logo.png" />
                <Divider />
                <Group gap={2} align="center" justify="center">
                    <Group gap={2}><IconCopyright size={16} /><Text>{year} Noone.click.</Text></Group><Text>This is a final project application developed for submission purposes at University of London</Text>
                </Group>

            </Stack>
        </footer>
    )
}