'use client';

import { Stack, Text, Title, Group, ActionIcon, CopyButton, Tooltip, Tabs, LoadingOverlay, Loader, Overlay, Container, Center, Alert, Flex, UnstyledButton, Typography, Rating } from "@mantine/core";
import { IconCheck, IconCopy, IconExclamationCircle, IconShield, IconShieldCheckFilled } from "@tabler/icons-react";
import { IntrospectTabs } from "@/app/components/client/IntrospectTabs";
import { RevokeTabs } from "@/app/components/client/RevokeTabs";
import React from "react";
import { BluredModal } from "@/app/components/BluredModal";
import { useDisclosure } from "@mantine/hooks";
import { CodeHighlight } from "@mantine/code-highlight";
import { ClientContext } from "@/app/contexts";
import { DevTools } from "@/app/components/client/dashboard/DevTools";
import { VerificationAlert } from "@/app/components/client/Alerts";
import { BorderAnimate, BorderAnimateProps } from '@gfazioli/mantine-border-animate';
import { isNotEmpty, useForm } from "@mantine/form";
import * as jose from 'jose'

export default function BusinessDashboard() {
    const me = React.useContext(ClientContext);
    const [opened, { open, close }] = useDisclosure();
    const [response, setResponse] = React.useState<string>('');

    const introspectForm = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            token: '',
            token_type: '',
        },
        validate: {
            token: isNotEmpty("Cannot be empty")
        }
    });

    const onIntrospect = async () => {
        introspectForm.validate();
        const values = introspectForm.getValues();
        if (me && me.credentials.secret) {
            if (me.credentials.authMethod === "Secret Basic") {

                const auth = Buffer.from(`${me.credentials.id}:${me.credentials.secret}`, 'binary').toString('base64');
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/introspect`,
                    {
                        method: "POST",
                        headers: {
                            "Content-Type": "application/json",
                            "Authorization": `Basic ${auth}`,
                        },
                        body: JSON.stringify({
                            token: values.token,
                            token_type: values.token_type,
                        }),
                    }
                );
                let response = await req.json();
                setResponse(JSON.stringify(response));
                open();
            } else if (me.credentials.authMethod === "Secret POST") {
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/introspect`,
                    {
                        method: "POST",
                        headers: {
                            "Content-Type": "application/json",
                        },
                        body: JSON.stringify({
                            token: values.token,
                            token_type: values.token_type,
                            client_id: me.credentials.id,
                            client_secret: me.credentials.secret
                        }),
                    }
                );

                let response = await req.json();
                setResponse(JSON.stringify(response));
                open();
            } else if (me.credentials.authMethod === "Secret JWT") {
                const jwt = await new jose.SignJWT({ 'jti': (Math.random() + 1).toString(36).substring(7) })
                    .setProtectedHeader({ alg: 'HS256' })
                    .setIssuer(me.credentials.id)
                    .setAudience(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token`)
                    .setExpirationTime('2h')
                    .setSubject(me.credentials.id)
                    .sign(new TextEncoder().encode(me.credentials.secret))

                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/introspect`,
                    {
                        method: "POST",
                        headers: {
                            "Content-Type": "application/json",
                        },
                        body: JSON.stringify({
                            token: values.token,
                            token_type: values.token_type,
                            client_assertion: jwt,
                            client_id: me.credentials.id,
                            client_assertion_type: "urn:ietf:params:oauth:client-assertion-type:jwt-bearer"
                        }),
                    }
                );
                let response = await req.json();
                setResponse(JSON.stringify(response));
                open();
            }
        }

    }

    const getMoreSecureMethod = () => {
        if (me) {
            let start = "More secure methods are:"
            if (me.credentials.authMethod === "Secret Basic") {
                return `${start} Secret POST, Secret JWT, Private JWT`
            } else if (me.credentials.authMethod === "Secret POST") {
                return `${start} Secret JWT, Private JWT`
            } else if (me.credentials.authMethod === "Secret JWT") {
                return `${start} Private JWT`
            } else {
                "This is the most secure method"
            }
        }
    }

    const getSecurityValue = () => {
        if (me) {
            if (me.credentials.authMethod === "Secret Basic") {
                return 1
            } else if (me.credentials.authMethod === "Secret POST") {
                return 2
            } else if (me.credentials.authMethod === "Secret JWT") {
                return 3
            } else {
                4
            }
        }
        return 0;
    }
    if (!me) return <LoadingOverlay />
    return (
        <>
            <BluredModal
                opened={opened}
                onClose={close}
                title={"Response from the API"}
                children={
                    <CodeHighlight
                        code={response}
                        language="json"
                        radius="md"
                    />
                }
            />
            <Stack align="center">
                <Stack    maw={1260}>
                <Title >Welcome, {me?.name}!</Title>
                <Group>
                    <Stack>
                        <Title order={6}>Your Client ID</Title>
                        <Stack style={{
                            borderWidth: 1,
                            borderColor: '#ffffff',
                            backgroundColor: "#2a2a2a",
                            borderRadius: 5,
                            padding: 10
                        }}>
                            <Group justify="flex-end">
                                <Text>{me?.credentials.id}</Text>
                                <CopyButton value={me?.credentials.id} timeout={2000}>
                                    {({ copied, copy }) => (
                                        <Tooltip label={copied ? 'Copied' : 'Copy'} withArrow position="right">
                                            <ActionIcon color={copied ? 'teal' : 'gray'} variant="subtle" onClick={copy}>
                                                {copied ? <IconCheck size={16} /> : <IconCopy size={16} />}
                                            </ActionIcon>
                                        </Tooltip>
                                    )}
                                </CopyButton>

                            </Group>


                        </Stack>
                    </Stack>

                    <Stack>
                        <Title order={6}> Your Client Secret</Title>
                        <Stack style={{
                            borderWidth: 1,
                            borderColor: '#ffffff',
                            backgroundColor: "#2a2a2a",
                            borderRadius: 5,
                            padding: 10
                        }}>
                            {me?.credentials.secret ? (
                                <Group justify="flex-end">
                                    <Text>{me.credentials.secret}</Text>
                                    <CopyButton value={me.credentials.secret} timeout={2000}>
                                        {({ copied, copy }) => (
                                            <Tooltip label={copied ? 'Copied' : 'Copy'} withArrow position="right">
                                                <ActionIcon color={copied ? 'teal' : 'gray'} variant="subtle" onClick={copy}>
                                                    {copied ? <IconCheck size={16} /> : <IconCopy size={16} />}
                                                </ActionIcon>
                                            </Tooltip>
                                        )}
                                    </CopyButton>
                                </Group>) :
                                <Stack gap={0}>
                                    <Text size="xs" c="dimmed" >It will appear here after successful verification</Text>
                                    <Loader color="gray" type="dots" />
                                </Stack>

                            }
                        </Stack>
                    </Stack>

                </Group>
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
                                <Text fw={700}>{me.credentials.authMethod}</Text>
                                <Tooltip label={getMoreSecureMethod()}>
                                    <Rating count={4} value={getSecurityValue()} readOnly emptySymbol={<IconShieldCheckFilled size={16} />} fullSymbol={<IconShieldCheckFilled color="teal" size={16} />} />
                                </Tooltip>
                            </Group>

                            <Text></Text>

                            {me.credentials.authMethod === "Secret Basic" ? (
                                <Stack gap={3}>
                                    <Text size="sm" >The "Authorization" header must be present in your requests.</Text>
                                    <Text size="sm">Use your secret instead of the password.</Text>
                                    <UnstyledButton
                                        component="a"
                                        target="_blank"
                                        href={"https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Authorization#basic_authentication_2"}>
                                        <Text size="sm" td={"underline"}>Learn more about headers here!</Text></UnstyledButton>
                                </Stack>
                            ) : me.credentials.authMethod === "Secret POST" ? (
                                <Text size="sm">Your ID and secret must be included in the body of the request</Text>
                            ) : (
                                <>
                                    <Text size="sm">You must create a Json Web Token (JWT) and sign it using your {me.credentials.authMethod === "Secret JWT" ? "secret with HMAC SHA-256" : "private key with RS256"} algorithm.</Text>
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
                <DevTools
                    form={introspectForm}
                    onCheck={onIntrospect}
                    children={
                        <BorderAnimate variant="glow" size="sm" w={"auto"} h={200}>
                            <Flex flex={1} gap={10} direction="column" align="center" justify="center" style={{ backgroundColor: "#343a40", borderRadius: 10 }}>
                                <Title>Welcome, {me?.name}!</Title>
                                <Text size="lg">Go to the <Text component="a" td="underline" href="/business/dashboard/authorisation" inherit>Authorisation</Text> tab to kick-off the verification process.</Text>

                            </Flex>
                        </BorderAnimate>
                    }
                    verificationStatus={me?.verificationStatus}
                />
            </Stack>
            </Stack>
        </>
    )


}

