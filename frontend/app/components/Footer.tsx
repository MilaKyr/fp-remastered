import { Stack, Image, Text, Group } from "@mantine/core";
import { IconCopyright } from "@tabler/icons-react";

export const Footer = () => {
    const year = new Date().getFullYear();
    return (
        <footer>
            <Stack pb={20} px={64} justify="center" align="center">
                <Image w={36} h={"auto"} src="/logo.png" />  
                <Group gap={2} align="center" justify="center">
                    <Group gap={2}><IconCopyright size={16} /><Text>{year} Noone.click.</Text></Group><Text>This is a final project application developed for submission purposes at University of London</Text>
                </Group>

            </Stack>
        </footer>
    )
}