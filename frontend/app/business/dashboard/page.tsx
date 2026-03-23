'use client';

import { Stack, Text, Title, LoadingOverlay, Flex } from "@mantine/core";
import React from "react";
import { BluredModal } from "@/app/components/BluredModal";
import { useDisclosure } from "@mantine/hooks";
import { CodeHighlight } from "@mantine/code-highlight";
import { ClientContext } from "@/app/contexts";
import { DevTools } from "@/app/components/client/dashboard/DevTools";
import { BorderAnimate, } from '@gfazioli/mantine-border-animate';
import { InformationSection } from "@/app/components/client/dashboard/InformationSection";
import { getAuthorisation } from "../requests";
import { ClientCredentials } from "../types";
import { useRouter } from "next/navigation";
import { ResourceNotFoundError, ServerError, UnauthorisedError } from "@/app/components/errorTypes";

/**
 * RP dashboard home page
 */
export default function BusinessDashboard() {
    // RP context
    const me = React.useContext(ClientContext);
    // router for redirection
    const router = useRouter();
    // indicator if data is visible
    const [opened, { open, close }] = useDisclosure();
    // API response
    const [response, setResponse] = React.useState<string>('');
    // RP's authorisation information 
    const [authInfo, setAuthInfo] = React.useState<ClientCredentials | undefined>();
    // indicator if resources has been loaded
    const [isLoading, setLoading] = React.useState(true);

    React.useState(() => {
        async function init() {
            try {
                // get authorisation information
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

    // Shows modal with the JSOn resposne from the endpoints
    const showModal = (response: string) => {
        setResponse(response);
        open();
    }

    // shows loading overlay while data are loading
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

