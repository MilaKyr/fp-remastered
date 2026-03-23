import { Group, Rating, Stack, Title, Tooltip, UnstyledButton, Text, useComputedColorScheme } from "@mantine/core"
import { IconExternalLink, IconShieldCheckFilled } from "@tabler/icons-react"

/**
 * Component shows the authentication information on the Home page
 * @param authMethod authentication method
 * @returns 
 */
export const AuthMethod = (props: { authMethod: string }) => {
    // gtet current color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    // creates a string with more secure methods than currently selected
    const getMoreSecureMethod = () => {
        let start = "More secure methods are:"
        if (props.authMethod === "Secret Basic") {
            return `${start} Secret POST, Secret JWT, Private JWT`
        } else if (props.authMethod === "Secret POST") {
            return `${start} Secret JWT, Private JWT`
        } else if (props.authMethod === "Secret JWT") {
            return `${start} Private JWT`
        }
        return "This is the most secure method";
    }

    // computes the security level of the current authentication method from 1 to 4
    const getSecurityValue = () => {
        if (props.authMethod === "Secret Basic") {
            return 1
        } else if (props.authMethod === "Secret POST") {
            return 2
        } else if (props.authMethod === "Secret JWT") {
            return 3
        }
        return 4;
    }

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
                        <Tooltip label={getMoreSecureMethod()}>
                            <Rating count={4} value={getSecurityValue()} readOnly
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