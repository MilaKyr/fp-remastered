import { Group, Rating, Stack, Title, Tooltip, UnstyledButton, Text, useComputedColorScheme } from "@mantine/core"
import { IconExternalLink, IconShieldCheckFilled } from "@tabler/icons-react"
import { getMoreSecureMethod, getSecurityValue } from "./utils";

/**
 * Component shows the authentication information on the Home page
 * @param authMethod authentication method
 * @returns 
 */
export const AuthMethod = (props: { authMethod: string }) => {
    // gtet current color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    return (
        <Stack>
            <Title order={6}>Your Open ID Connect authorisation method</Title>
            <Stack style={{
                borderWidth: 1,
                borderColor: computedColorScheme === "dark" ? '#ffffff' : "#000000",
                backgroundColor: computedColorScheme === "dark" ? "#2a2a2a" : "#dee2e6",
                borderRadius: 5,
                padding: 10
            }}>
                <Stack gap={5}>
                    <Group justify="space-between">
                        <Text fw={700}>{props.authMethod}</Text>
                        <Tooltip label={getMoreSecureMethod(props.authMethod)}>
                            <Rating id='rating' count={4} value={getSecurityValue(props.authMethod)} readOnly
                                emptySymbol={<IconShieldCheckFilled size={16} aria-label="Blank shield" />} fullSymbol={<IconShieldCheckFilled color="teal" size={16} aria-label="Filled shield" />} />
                        </Tooltip>
                    </Group>

                    {props.authMethod === "Secret Basic" ? (
                        <Stack gap={3}>
                            <Text size="sm" >The "Authorization" header must be present in your requests.</Text>
                            <Text size="sm">Use your secret instead of the password.</Text>
                            <UnstyledButton
                                component="a"
                                target="_blank"
                                href={"https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Authorization#basic_authentication_2"}>
                                <Text size="sm" td={"underline"}>Learn more about headers here! (opens in new window)</Text></UnstyledButton>
                        </Stack>
                    ) : props.authMethod === "Secret POST" ? (
                        <Text size="sm">Your ID and secret must be included in the body of the request</Text>
                    ) : (
                        <>
                            <Text size="sm">You must create a Json Web Token (JWT) and sign it using your {props.authMethod === "Secret JWT" ? "secret with HMAC SHA-256" : "private key with RS256"} algorithm.</Text>
                            <Group gap={3}>
                                <Text size="sm">Noone configurations are available under  </Text>
                                <Text size="sm" fs="italic">{process.env.NEXT_PUBLIC_HTTP_ADDRESS}/.well-known/openid-configuration</Text>

                            </Group>
                            <UnstyledButton
                                component="a"
                                target="_blank"
                                href={"https://openid.net/specs/openid-connect-core-1_0.html#ClientAuthentication"}>
                                <Group gap={3} align="flex-end">
                                    <Text size="sm" td={"underline"}>Learn more about client authentication here! (opens in new window)</Text><IconExternalLink size={18} aria-label="External link" /></Group></UnstyledButton>
                        </>
                    )}
                </Stack>
            </Stack>
        </Stack>
    )
}