import { Group, Rating, Stack, Title, Tooltip, UnstyledButton, Text } from "@mantine/core"
import { IconShieldCheckFilled } from "@tabler/icons-react"

export const AuthMethod = (props: { authMethod: string }) => {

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
                borderColor: '#ffffff',
                backgroundColor: "#2a2a2a",
                borderRadius: 5,
                padding: 10
            }}>
                <Stack gap={5}>
                    <Group justify="space-between">
                        <Text fw={700}>{props.authMethod}</Text>
                        <Tooltip label={getMoreSecureMethod()}>
                            <Rating count={4} value={getSecurityValue()} readOnly emptySymbol={<IconShieldCheckFilled size={16} />} fullSymbol={<IconShieldCheckFilled color="teal" size={16} />} />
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
                                <Text size="sm" td={"underline"}>Learn more about headers here!</Text></UnstyledButton>
                        </Stack>
                    ) : props.authMethod === "Secret POST" ? (
                        <Text size="sm">Your ID and secret must be included in the body of the request</Text>
                    ) : (
                        <>
                            <Text size="sm">You must create a Json Web Token (JWT) and sign it using your {props.authMethod === "Secret JWT" ? "secret with HMAC SHA-256" : "private key with RS256"} algorithm.</Text>
                            <Group gap={3}>
                                <Text size="sm">Noone configurations are available under </Text>
                                <UnstyledButton
                                    component="a"
                                    target="_blank"
                                    href={`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/.well-known/openid-configuration`}>
                                    <Text size="sm" td={"underline"}>{process.env.NEXT_PUBLIC_HTTP_ADDRESS}/.well-known/openid-configuration</Text></UnstyledButton>

                            </Group>
                            <UnstyledButton
                                component="a"
                                target="_blank"
                                href={"https://openid.net/specs/openid-connect-core-1_0.html#ClientAuthentication"}>
                                <Text size="sm" td={"underline"}>Learn more about client authentication here!</Text></UnstyledButton>
                        </>
                    )}



                </Stack>


            </Stack>
        </Stack>
    )
}