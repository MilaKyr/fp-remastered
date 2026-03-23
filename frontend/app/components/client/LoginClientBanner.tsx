import { Avatar, Group, Stack, Text } from "@mantine/core"
import { base64Image } from "../utils"

/**
 * Banner on the login page
 * @param name RP's name
 * @param logo RP's logo 
 */
export const LoginClientBanner = (props: {name: string, logo: string}) => {
    return (
        <Stack justify="center" align="center" gap={4}>
            <Avatar aria-label="Company logo" style={{ marginBottom: 25 }} size="xl" src={base64Image(props.logo)} />
            <Group gap={5}><Text size="md">Sign in to</Text><Text size="md" fw={700}>NoOne</Text></Group>
            <Group gap={5}><Text size="lg">to continue to</Text><Text size="lg" fw={700}>{props.name}</Text></Group>
        </Stack>
    )
}