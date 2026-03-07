'use client';

import React from "react";
import { Stack, Title, Group, Button, Divider, Select, Textarea, useComputedColorScheme, Text, Fieldset } from "@mantine/core";
import { useForm } from "@mantine/form";
import { randomId, useViewportSize } from "@mantine/hooks";
import { notifications } from "@mantine/notifications";
import { RedirectUrls } from "@/app/components/client/RedirectUrls";
import { Claims } from "@/app/components/client/Claims";
import { VerificationAlert } from "@/app/components/client/Alerts";
import { getAuthorisation, getMyRedirectUrls, updateAuthorisation } from "../../requests";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { nprogress } from "@mantine/nprogress";
import { useRouter } from "next/navigation";
import { UnauthorisedError } from "@/app/components/errorTypes";
import { ClientCredentials } from "../../types";
import { ClientContext } from "@/app/contexts";



export default function BusinessDashboard() {
    const me = React.useContext(ClientContext);
    const [authInfo, setAuthInfo] = React.useState<ClientCredentials | undefined>();
    const router = useRouter();
    const { width } = useViewportSize();
    const [isLoading, setLoading] = React.useState(true);
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true })
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";


    async function init() {
        const authInfo = await getAuthorisation();
        setAuthInfo(authInfo);
        const redirects = await getMyRedirectUrls();
        settingsForm.initialize({
            auth_method: authInfo.authMethod || 'Secret Basic',
            public_key: authInfo.key || '',
            redirect_urls: redirects.map(value => ({ address: value, key: randomId() })),
        })
        setLoading(false);
    }

    React.useEffect(() => {
        init();
    }, [])



    const updateSettings = async (values: { auth_method: string, public_key: string; redirect_urls: { address: string; key: string }[] }) => {
        nprogress.start();
        try {
            let urls = values.redirect_urls.map((red) => (red.address));
            let status = await updateAuthorisation(values.auth_method, values.public_key, urls);
            if (status === "success") {
                notifications.show({
                    color: 'green',
                    title: 'Done!',
                    message: 'The data has been updated',
                });
            } else {
                throw Error()
            }
        } catch (error) {
            if (error instanceof UnauthorisedError) {
                router.replace(`/login?callbackUrl=/dashboard`);
            } else {
                notifications.show({
                    color: 'red',
                    title: 'Oops!',
                    message: 'Something went wrong. Try again in a few minutes...',
                });
            }
        } finally {
            await init();
            nprogress.complete();
        }
    }



    const settingsForm = useForm({
        mode: 'controlled',
        initialValues: {
            auth_method: '',
            public_key: '',
            redirect_urls: [
                { address: '', key: randomId() },
            ],
        },
        validate: {
            redirect_urls: {
                address: (value) => !value.startsWith("https://") ? 'It should start with HTTPS://' : null
            }
        }
    });


    const addresses = settingsForm.getValues().redirect_urls.map((item) => item.key);

    const removeUrl = (index: number) => {
        if (settingsForm.getValues().redirect_urls.length > 1) {
            settingsForm.removeListItem("redirect_urls", index);
            return;
        }
        notifications.show({
            color: "red",
            title: "Fill out at least one redirect URL",
            message: 'If you plan to use authorisation with us, you should provide the URL to redirect users to.',
            withCloseButton: true,
            autoClose: false
        })
    }


    if (isLoading) return <LoadingOverlay />
    return (
        <Stack justify="center" align="center">
            <Stack maw={1560} miw={width * 0.5}>
                <Title>Set up your authorisation with NoOne</Title>
                <form onSubmit={settingsForm.onSubmit(updateSettings)} aria-label="Authorisation settings">
                         <Fieldset legend="Authorisation">
                            <Stack>
                        <VerificationAlert status={authInfo?.verificationStatus || 'Secret Basic'} />
                       
                        <Select
                            required
                            description={<Text size="xs" c={dimmed}>Method you'll be using to verify yourself at /token and /userinfo endpoints</Text>}
                            key={settingsForm.key('auth_method')}
                            {...settingsForm.getInputProps('auth_method')}
                            label="Authorisation method"
                            data={["Secret Basic", "Secret POST", "Private JWT", "Secret JWT"]}
                        />

                        <Textarea
                            resize="vertical"
                            minRows={8}
                            description={<Text size="xs" c={dimmed}>Provide a 2048-bits public RSA key in PKCS#8 format</Text>}
                            label="Public RSA key"
                            placeholder="-----BEGIN PUBLIC KEY-----MIGfMA0GCSqGSIb3D...."
                            required
                            key={settingsForm.key('public_key')}
                            {...settingsForm.getInputProps('public_key')} />

                        <RedirectUrls
                            form={settingsForm}
                            addresses={addresses}
                            removeUrl={removeUrl} />

                        
                        <Divider/>
                        <Group justify="flex-end" align="flex-end">
                            <Button type="submit">Save</Button>
                        </Group>
                        </Stack>
                    </Fieldset>
                </form>

                <Claims />
            </Stack >

        </Stack >

    )


}

