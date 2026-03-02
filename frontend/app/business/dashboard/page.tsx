'use client';

import { Stack, Text, Title, Group, ActionIcon, CopyButton, Tooltip, LoadingOverlay, Loader, Flex, UnstyledButton, Rating } from "@mantine/core";
import { IconCheck, IconCopy, IconShieldCheckFilled } from "@tabler/icons-react";
import React from "react";
import { BluredModal } from "@/app/components/BluredModal";
import { useDisclosure } from "@mantine/hooks";
import { CodeHighlight } from "@mantine/code-highlight";
import { ClientContext } from "@/app/contexts";
import { DevTools } from "@/app/components/client/dashboard/DevTools";
import { BorderAnimate, } from '@gfazioli/mantine-border-animate';
import { isNotEmpty, useForm } from "@mantine/form";
import * as jose from 'jose'
import { TechInfoField } from "@/app/components/client/dashboard/TechInfoField";
import { AuthMethod } from "@/app/components/client/dashboard/AuthMethod";
import { InformationSection } from "@/app/components/client/dashboard/InformationSection";
import { getAuthorisation } from "../requests";
import { ClientCredentials } from "../types";

export default function BusinessDashboard() {
    const me = React.useContext(ClientContext);
    const [opened, { open, close }] = useDisclosure();
    const [response, setResponse] = React.useState<string>('');
    const [authInfo, setAuthInfo] = React.useState<ClientCredentials | undefined>();
    const [isLoading, setLoading] = React.useState(true);

    React.useState(() => {
        async function init() {
            let authInfo = await getAuthorisation();
            setAuthInfo(authInfo);
            setLoading(false);
        }
        init();
    })
    

    const showModal = (response: string) => {
        setResponse(response);
        open();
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
                <Stack maw={1260}>
                    {authInfo && (<><InformationSection secret={authInfo.secret || "Unavailable yet ..."} authMethod={authInfo.authMethod} />
                    <DevTools
                        authMethod={authInfo?.authMethod}
                        secret={authInfo.secret}
                        onCheck={showModal}
                        children={
                            <BorderAnimate variant="glow" size="sm" w={"auto"} h={200}>
                                <Flex flex={1} gap={10} direction="column" align="center" justify="center" style={{ backgroundColor: "#343a40", borderRadius: 10 }}>
                                    <Title>Welcome, {me?.name}!</Title>
                                    <Text size="lg">Go to the <Text component="a" td="underline" href="/business/dashboard/authorisation" inherit>Authorisation</Text> tab to kick-off the verification process.</Text>

                                </Flex>
                            </BorderAnimate>
                        }
                        verificationStatus={authInfo.verificationStatus}
                    /></>) }
                </Stack>
            </Stack>
        </>
    )


}

