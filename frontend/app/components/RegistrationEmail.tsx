import { Stack, Group, Text, Title, Image, useComputedColorScheme, AspectRatio } from "@mantine/core";

/**
 * Component that renders information to check email after successful registration
 * @param email email to check 
 */
export const RegistrationEmail = (props: { email: string }) => {
    // current color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    return (
        <Stack align="center" justify="center" px={64} py={{ base: 24, xs: 24, sm: 70, lg: 120, xl: 120 }}>
            <Stack align="flex-start" justify="flex-start">
                <Group gap={80} align="center" justify="flex-start">
                    <Image
                        visibleFrom="sm"
                        w="auto"
                        alt="Opened email"
                        src={computedColorScheme === "light" ? "/email-light.png" : "/email-dark.png"}
                    />

                    <Image
                        hiddenFrom="sm"
                        w={300}
                        alt="Opened email"
                        src={computedColorScheme === "light" ? "/email-light.png" : "/email-dark.png"}
                    />

                    <Stack gap={32}>
                        <Stack gap={24}>
                            <Title>Activate Your Account</Title>
                            <Text>We’ve sent an activation link to {props.email} — please check your inbox (and spam folder, just in case!).</Text>
                            <Text>Click the link in the email to activate your NoOne account.</Text>
                            <Text><Text fw={700} component="span">Didn’t get the email?</Text> You might already have a NoOne account with this email.</Text>
                            <Text>Try <Text component="a" td="underline" href={"/login"}>logging in</Text> to update your profile — or give it another go in a few minutes. Sometimes it’s just a small technical hiccup!</Text>
                        </Stack>
                    </Stack>
                </Group>
            </Stack>
        </Stack>
    )
}