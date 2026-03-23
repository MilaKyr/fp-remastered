'use client';

import React from "react";
import { Stack, Title, Group, Button, Textarea, useComputedColorScheme, Text, Stepper, Checkbox, Center } from "@mantine/core";
import { isNotEmpty, useForm } from "@mantine/form";
import { randomId, useDisclosure, useViewportSize } from "@mantine/hooks";
import { notifications } from "@mantine/notifications";
import { RedirectUrls } from "@/app/components/client/RedirectUrls";
import { Claims } from "@/app/components/client/Claims";
import { VerificationAlert } from "@/app/components/client/Alerts";
import { getAuthorisation, getDomainFile, getFeaturesFile, getMyRedirectUrls, getMyScopes, updateAuthorisation, updateScopes } from "../../requests";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { nprogress } from "@mantine/nprogress";
import { useRouter } from "next/navigation";
import { UnauthorisedError } from "@/app/components/errorTypes";
import { ClientCredentials } from "../../types";
import { File as FileComponent } from "@/app/components/client/dashboard/Files";
import { AuthMethodSelection } from "@/app/components/client/dashboard/AuthMethodSelection";
import { WretchResponse } from "wretch";
import { getScopeIds } from "@/app/(auth)/utils";

/**
 * RP dashboard
 */
export default function BusinessDashboard() {
    // authentication information
    const [authInfo, setAuthInfo] = React.useState<ClientCredentials | undefined>();
    // router to redirect
    const router = useRouter();
    // screen width for proper sizing
    const { width } = useViewportSize();
    // indicator if the resources has been loaded
    const [isLoading, setLoading] = React.useState(true);
    // file placeholder for domain ownership documentation
    const [domainFile, setDomainFile] = React.useState<File | null>(null);
    // selected scopes
    const [selectedScopes, setSelectedScopes] = React.useState<{
        scope_type: string;
        purpose: string;
        optional: boolean;
        key: number;
    }[]>([]);
    // error placeholder for domain ownership file
    const [domainFileError, { toggle: domainToggle }] = useDisclosure(false);
    //  error placeholder for feature description file
    const [featuresFileError, { toggle: featureToggle }] = useDisclosure(false);
    // placeholder for feature description file
    const [featuresFile, setFeaturesFile] = React.useState<File | null>(null);
    // submit button loading state
    const [loadingButton, setLoadingButton] = React.useState(false);
    // current color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true })
    // gray color based on color scheme
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";
    // currently active step
    const [active, setActive] = React.useState(0);

    // Returns the next step if conditions are met
    const nextStep = async () => {
        if (active == 1) {
            const errors = settingsForm.validateField("public_key");
            if (errors.hasError) {
                return;
            }
        // if currently on step 2
        } else if (active === 2) {
            // validate URLs
            const errors = settingsForm.validateField("redirect_urls");
            if (errors.hasError) {
                // if errors are present, select the URLs without HTTPS schema and set error message
                const urls = settingsForm.getValues().redirect_urls;
                for (var i = 0; i < urls.length; i++) {
                    if (!urls[i].address.startsWith("https://")) {
                        settingsForm.setFieldError(`redirect_urls.${i}.address`, "It should be secure schema: HTTPS://")
                        console.log(`redirect_urls.${i}.address`);
                    }
                }
                return;
            }
        } else if (active === 3) {
            if (domainFile === null && featuresFile === null) {
                domainToggle();
                featureToggle();
                return;
            } else if (domainFile === null) {
                domainToggle();
                return;
            } else if (featuresFile === null) {
                featureToggle();
                return;
            }
        } else if (active === 5) {
            const errors = settingsForm.validate();
            if (errors.hasErrors) {
                return;
            }
            await sendData();
        }
        setActive((current) => (current < 5 ? current + 1 : current))
    };

    // UPdates current step
    const prevStep = () => setActive((current) => (current > 0 ? current - 1 : current));

    async function init() {
        const authInfo = await getAuthorisation();
        setAuthInfo(authInfo);
        const redirects = await getMyRedirectUrls();
        if (redirects.length == 0) {
            redirects.push("");
        }
        try {
            let domainRes = await getDomainFile();
            setDomainFile(await getFile(domainRes, "domain.pdf") || null)
        } catch (error) { }
        try {
            let featuresRes = await getFeaturesFile();
            setFeaturesFile(await getFile(featuresRes, "FeaturesDescription.pdf") || null);
        } catch (error) { }
        const scopes = await getMyScopes();
        setSelectedScopes(scopes);
        settingsForm.initialize({
            auth_method: authInfo.authMethod || 'Secret Basic',
            public_key: authInfo.key || '',
            redirect_urls: redirects.map(value => ({ address: value, key: randomId() })),
            claims: scopes.map(value => ({
                key: `${value.key}`, purpose: value.purpose,
                mandatory: !value.optional, name: value.scope_type
            })),
            confirmCheck: false
        })
        setLoading(false);
    }

    React.useEffect(() => {
        init();
    }, [])

    const setDFile = (file: File | null) => {
        setDomainFile(file);
        if (file !== null && domainFileError) {
            domainToggle();
        }
    }

    const setFFile = (file: File | null) => {
        setFeaturesFile(file);
        if (file !== null && featuresFileError) {
            featureToggle();
        }
    }

    async function sendData() {
        nprogress.start();
        setLoadingButton(true);
        try {
            const values = settingsForm.getValues();
            let settingsUpdated = await updateSettings(values.auth_method, values.public_key, values.redirect_urls);
            await uploadDocuments();
            let newStatus = await restartVerification(values.claims);
            if (newStatus && settingsUpdated === "success") {
                notifications.show({
                    title: "Done!",
                    message: "Your data has been updated",
                    color: "green"
                });
                await init();

            }
        } finally {
            setLoadingButton(false);
            nprogress.complete();
        }

    }



    const updateSettings = async (auth_method: string, public_key: string, redirect_urls: { address: string; key: string }[]) => {
        let urls = redirect_urls.map((red) => (red.address));
        return await updateAuthorisation(auth_method, public_key, urls);
    }

    const getFile = async (response: WretchResponse, defaultName: string) => {
        if (response.status === 200) {
            let blob = await response.blob();
            let header = response.headers.get('Content-Disposition');
            if (header) {
                const parts = header!.split(';');
                const name = parts[1].split('=')[1];
                return new File([blob], name.replace(/\"/g, ''))
            } else {
                return new File([blob], defaultName)
            }
        }
    }
    const uploadDocuments = async () => {
        if (domainFile && featuresFile) {
            await sendFile(domainFile, "domain");
            await sendFile(featuresFile, "features");
        }
    }

    const sendFile = async (file: File, filename: string) => {
        const formData = new FormData();
        formData.append('file', file);
        formData.append('name', filename);
        await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/api/business/files`, {
            method: "POST",
            body: formData,
            credentials: "include"
        });

    }
    const settingsForm = useForm({
        mode: 'controlled',
        clearInputErrorOnChange: true,
        initialValues: {
            auth_method: '',
            public_key: '',
            redirect_urls: [
                { address: '', key: randomId() },
            ],
            claims: [
                { name: '', purpose: '', mandatory: false, key: randomId() },
            ],
            confirmCheck: false
        },
        validate: {
            public_key: isNotEmpty("Cannot be empty!"),
            confirmCheck: (value) => value ? null : "Must be checked!",
            redirect_urls: {
                address: (value) => !value.startsWith("https://") ? 'It should start with HTTPS://' : null
            },
            claims: {
                name: isNotEmpty("Cannot be empty!"),
                purpose: isNotEmpty("Cannot be empty!"),
            },

        }
    });


    const restartVerification = async (claims: {
        key: string; purpose: string; mandatory: boolean; name: string;
    }[]
    ) => {

        try {
            let scopesId = await getScopeIds();
            // Double check for duplicates
            let seen = new Set();
            let scopes = claims.flatMap((claim) => {
                let id;
                if (claim.name === "openid") {
                    id = scopesId.openid;
                } else if (claim.name === "auth_time") {
                    id = scopesId.auth_time;
                } else if (claim.name === "photo") {
                    id = scopesId.photo;
                } else if (claim.name === "title") {
                    id = scopesId.title;
                } else if (claim.name === "gender") {
                    id = scopesId.gender;
                } else if (claim.name === "name") {
                    id = scopesId.name;
                } else if (claim.name === "surname") {
                    id = scopesId.surname;
                } else if (claim.name === "occupation") {
                    id = scopesId.occupation;
                } else if (claim.name === "date_of_birth") {
                    id = scopesId.date_of_birth;
                } else if (claim.name === "company") {
                    id = scopesId.company;
                } else if (claim.name === "username") {
                    id = scopesId.username;
                } else if (claim.name === "email") {
                    id = scopesId.email;
                } else if (claim.name === "address") {
                    id = scopesId.address;
                } else if (claim.name === "phone") {
                    id = scopesId.phone;
                }
                if (id && !seen.has(id)) {
                    seen.add(id);
                    return { id: id, purpose: claim.purpose, optional: !claim.mandatory }
                }
            });
            return await updateScopes(scopes.filter((claim) => claim !== undefined));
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
        }
    }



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
                <VerificationAlert status={authInfo?.verificationStatus || 'Secret Basic'} />
                <form onSubmit={settingsForm.onSubmit(sendData)} aria-label="Authorisation settings">
                    <Stepper active={active} onStepClick={setActive} allowNextStepsSelect={false}>
                        <Stepper.Step label="Authorisation method" description="Authorise">
                            <AuthMethodSelection form={settingsForm} />
                        </Stepper.Step>
                        <Stepper.Step label="Public key" description="Decrypt data">
                            <Textarea
                                autosize
                                resize="vertical"
                                minRows={8}
                                description={<Text size="xs" component="span" c={dimmed}>Provide a 2048-bits public RSA key in PKCS#8 format</Text>}
                                label="Public RSA key"
                                placeholder="-----BEGIN PUBLIC KEY-----MIGfMA0GCSqGSIb3D...."
                                required
                                key={settingsForm.key('public_key')}
                                {...settingsForm.getInputProps('public_key')} />
                        </Stepper.Step>
                        <Stepper.Step label="Redirect URIs" description="Redirect users">
                            <RedirectUrls
                                form={settingsForm}
                                addresses={addresses}
                                removeUrl={removeUrl} />

                        </Stepper.Step>
                        <Stepper.Step label="Documents" description="Describe who you are">
                            <Stack>
                                <FileComponent file={domainFile} setFile={setDFile} label={"Proof of domain ownership"} error={domainFileError} />
                                <FileComponent file={featuresFile} setFile={setFFile} label={"Features description"} error={featuresFileError} />
                            </Stack>
                        </Stepper.Step>
                        <Stepper.Step label="Scopes" description="Select what to ask for">
                            <Claims
                                verificationStatus={authInfo?.verificationStatus}
                                form={settingsForm} usedClaims={new Set(selectedScopes.map(value => (value.scope_type)))} />
                        </Stepper.Step>
                        <Stepper.Completed>
                            <Center py={24}>
                                <Checkbox
                                    required
                                    key={settingsForm.key(`confirmCheck`)}
                                    {...settingsForm.getInputProps(`confirmCheck`, { type: 'checkbox' })}
                                    label="I hereby verify that the data I have provided is accurate and correct."
                                />
                            </Center>

                        </Stepper.Completed>
                    </Stepper>

                    <Group justify="center" mt="xl">
                        <Button disabled={loadingButton} variant="default" onClick={prevStep}>Back</Button>
                        <Button type={active === 5 ? "submit" : "button"} loading={loadingButton} onClick={nextStep}>{active === 5 ? "Send" : "Next step"}</Button>
                    </Group>
                </form>
            </Stack >
        </Stack >

    )


}

