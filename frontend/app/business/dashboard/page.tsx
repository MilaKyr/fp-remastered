'use client';

import { Stack, Text, Title, LoadingOverlay, Flex } from "@mantine/core";
import React from "react";
import { BluredModal } from "@/app/components/BluredModal";
import { useDisclosure, useViewportSize } from "@mantine/hooks";
import { CodeHighlight } from "@mantine/code-highlight";
import { ClientContext } from "@/app/contexts";
import { DevTools } from "@/app/components/client/dashboard/DevTools";
import { BorderAnimate, } from '@gfazioli/mantine-border-animate';
import { InformationSection } from "@/app/components/client/dashboard/InformationSection";
import { getAuthorisation } from "../requests";
import { ClientCredentials } from "../types";
import { useRouter } from "next/navigation";
import { ResourceNotFoundError, ServerError, UnauthorisedError } from "@/app/components/errorTypes";

export default function BusinessDashboard() {
    const { width } = useViewportSize();
    const me = React.useContext(ClientContext);
    const router = useRouter();
    const [opened, { open, close }] = useDisclosure();
    const [response, setResponse] = React.useState<string>('');
    const [authInfo, setAuthInfo] = React.useState<ClientCredentials | undefined>();
    const [isLoading, setLoading] = React.useState(true);

    React.useState(() => {
        async function init() {
            try {
                let authInfo = await getAuthorisation();
                setAuthInfo(authInfo);
                setLoading(false);
            } catch (error) {
                if (error instanceof UnauthorisedError) {
                    router.replace(`/business/login?callbackUrl=/business/dashboard`);
                } else if (error instanceof ResourceNotFoundError) {
                    router.replace("/notFound")
                } else if (error instanceof ServerError) {
                    router.replace("/Error")
                }
            }

        }
        init();
    })


    const showModal = (response: string) => {
        setResponse(response);
        open();
    }



    if (isLoading) return <LoadingOverlay />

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
                <Stack w={{base: width / 2, xs: width, sm: width, md: width/ 1.5, lg: width / 2, xl: width/ 2}}>
                    {authInfo && (<><InformationSection secret={authInfo.secret || "Unavailable yet ..."} authMethod={authInfo.authMethod} />
                        <DevTools
                            authMethod={authInfo?.authMethod}
                            secret={authInfo.secret}
                            onCheck={showModal}
                            children={
                                <BorderAnimate variant="glow" size="sm" w={"auto"} h={200}>
                                    <Flex flex={1} gap={10} direction="column" align="center" justify="center" style={{ backgroundColor: "#343a40", borderRadius: 10 }}>
                                        <Title>Welcome, {me?.name}!</Title>
                                        {authInfo.verificationStatus === "InReview" ? <>
                                        <Text size="lg">Your verification is being processed as you read it!</Text>
                                        <Text size="lg">We'll inform about our decision on email.</Text></> : authInfo.verificationStatus === "Denied" ? (
                                            <Text size="lg">Unfortunately, your request was denied! More information can be found in the email</Text>
                                        ) :
                                        <Text size="lg">Go to the <Text component="a" td="underline" href="/business/dashboard/authorisation" inherit>Authorisation</Text> tab to kick-off the verification process.</Text>
                                        }
                                    </Flex>
                                </BorderAnimate>
                            }
                            verificationStatus={authInfo.verificationStatus}
                        /></>)}
                </Stack>
            </Stack>
        </>
    )


}

