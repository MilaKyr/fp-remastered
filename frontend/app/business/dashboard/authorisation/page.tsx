'use client';

import React from "react";
import { Table, Stack, TextInput, Text, Title, Group, FileButton, Button, FileInput, Pill, RingProgress, Center, ActionIcon, Loader, Alert, CopyButton, Tooltip, Switch, Divider, Select, Textarea, } from "@mantine/core";
import { IconAt, IconCheck, IconCircleCheck, IconCircleX, IconCopy, IconExclamationCircle, IconFileDownload, IconInfoCircle, IconKeyFilled, IconLoader, IconTrash, IconUpload, IconWorldWww, IconX } from "@tabler/icons-react";
import { useForm } from "@mantine/form";
import { randomId, useDisclosure, useForceUpdate, useViewportSize } from "@mantine/hooks";
import { notifications } from "@mantine/notifications";
import { RedirectUrls } from "@/app/components/client/RedirectUrls";
import { Claims } from "@/app/components/client/Claims";
import { VerificationAlert } from "@/app/components/client/Alerts";
import { PDF_MIME_TYPE } from "@mantine/dropzone";
import { ClientContext } from "@/app/contexts";
import { getScopeIds, getScopes } from "@/app/(auth)/utils";
import { getDomainFile, getFeaturesFile, getMyRedirectUrls, getMyScopes, updateAuthorisation, updateScopes } from "../../requests";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { nprogress } from "@mantine/nprogress";
import JSZip from 'jszip';
import { WretchResponse } from "wretch";
import { useRouter } from "next/navigation";
import { ResourceNotFoundError, ServerError, UnauthorisedError } from "@/app/components/errorTypes";

const data = [
    {
        group: 'Personal information',
        items: [
            "Title",
            "Photo", 'Name', 'Surname', "Username", "Gender", "Date of birth"]
    },
    { group: 'Professional', items: ['Occupation', 'Company'] },
    { group: 'Communication', items: ['Phone', 'Email', "Address"] },
    { group: 'Open ID Connect', items: ['Open ID', "Authorisation Time"] },
];



export default function BusinessDashboard() {
    const me = React.useContext(ClientContext);
    const router = useRouter();
    const { width } = useViewportSize();
    const [domainFile, setDomainFile] = React.useState<File | null>(null);
    const [domainFileError, { toggle: domainToggle }] = useDisclosure(false);
    const [featuresFileError, { toggle: featureToggle }] = useDisclosure(false);
    const [featuresFile, setFeaturesFile] = React.useState<File | null>(null);
    const resetRef = React.useRef<() => void>(null);
    const [isLoading, setLoading] = React.useState(true);
    const [data, setData] = React.useState([
        {
            group: 'Personal information',
            items: [
                { label: "Title", value: "title", disabled: false },
                { label: "Photo", value: "photo", disabled: false },
                { label: 'Name', value: "name", disabled: false },
                { label: 'Surname', value: "surname", disabled: false },
                { label: "Username", value: "username", disabled: false },
                { label: "Gender", value: "gender", disabled: false },
                { label: "Date of birth", value: "date_of_birth", disabled: false },
            ]
        },
        {
            group: 'Professional', items: [
                { label: 'Occupation', value: "occupation", disabled: false },
                { label: 'Company', value: "company", disabled: false },
            ]
        },
        {
            group: 'Communication', items: [
                { label: 'Phone', value: "phone", disabled: false },
                { label: 'Email', value: "email", disabled: false },
                { label: "Address", value: "address", disabled: false },
            ]
        },
        {
            group: 'Open ID Connect', items: [
                { label: 'Open ID', value: "open_id", disabled: false },
                { label: "Authorisation Time", value: "auth_time", disabled: false },
            ]
        },
    ]);

    const onDownload = (file: File) => {
        const link = document.createElement("a");
        const fileUrl = URL.createObjectURL(file);
        link.download = file.name;
        link.href = fileUrl;
        link.click();
    };

    const unzip = async (file: Blob, setFile: (file: File) => void) => {
        const zip = new JSZip();
        const zipContent = await zip.loadAsync(file);
        for (const zobj of Object.values(zipContent.files)) {
            if (zobj.dir) continue;
            const zblob = await zobj.async("blob");
            const zfile = new File([zblob], zobj.name, {
                lastModified: zobj.date.getTime(),
                type: 'application/pdf'
            });
            console.log("zfile", zfile);
            setFile(zfile);
        }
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

    React.useEffect(() => {
        async function init() {
            const scopes = await getMyScopes();
            const redirects = await getMyRedirectUrls();
            let domainRes = await getDomainFile();
            setDomainFile(await getFile(domainRes, "domain.pdf") || null)
            let featuresRes = await getFeaturesFile();
            setFeaturesFile(await getFile(featuresRes, "FeaturesDescription.pdf") || null)
            let newClaims = disableUsedClaims(new Set(scopes.map(value => (value.scope_type))));
            setData(newClaims);
            settingsForm.initialize({
                auth_method: me?.credentials.authMethod || 'Secret Basic',
                public_key: me?.key || '',
                redirect_urls: redirects.map(value => ({ address: value, key: randomId() })),
            })
            form.initialize({
                claims: scopes.map(value => ({
                    key: `${value.key}`, purpose: value.purpose,
                    mandatory: !value.optional, name: value.scope_type
                })),
            })
        }

        init();
        if (me) {
            form.setFieldValue("public_key", me.key);
            form.setFieldValue("auth_method", me.credentials.authMethod);
            setLoading(false);
        }
    }, [me])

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
            nprogress.complete();
        }
    }

    const restartVerification = async (values: {
        claims: {
            key: string; purpose: string; mandatory: boolean; name: string;
        }[]
    }) => {
        if (!domainFile && !featuresFile) {
            domainToggle();
            featureToggle();
            return;
        }
        if (!domainFile) {
            domainToggle();
            return;
        }
        if (!featuresFile) {
            featureToggle();
            return;
        }
        try {
            await sendFile(domainFile, "domain");
            await sendFile(featuresFile, "features");
            let scopesId = await getScopeIds();
            // Double check for duplicates
            let seen = new Set();
            let scopes = values.claims.flatMap((claim) => {
                let id;
                if (claim.name === "open_id") {
                    id = scopesId.open_id;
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
           let status = await updateScopes(scopes.filter((claim) => claim !== undefined));
           console.log(status);
           if (status !== me?.verificationStatus) {
                router.refresh();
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
    });

    const form = useForm({
        mode: 'controlled',
        initialValues: {
            claims: [
                { name: '', purpose: '', mandatory: false, key: randomId() },
            ],
        },
    });

    const claims = form.getValues().claims.map((item) => item.key);

    const addresses = settingsForm.getValues().redirect_urls.map((item) => item.key);

    const removeUrl = (index: number) => {
        if (settingsForm.getValues().redirect_urls.length > 1) {
            form.removeListItem("redirect_urls", index);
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

    const addNewClaim = () => {
        let selectedClaims = new Set(form.getValues().claims.map((item) => item.name));
        setData([...disableUsedClaims(selectedClaims)]);
        form.insertListItem('claims', { name: '', purpose: '', mandatory: false, key: randomId() });
    }

    const disableUsedClaims = (selectedClaims: Set<string>
    ): { group: string, items: { label: string, value: string, disabled: boolean }[] }[] => {
        let newClaims = [...data]
        for (let i = 0; i < newClaims.length; i++) {
            let group = newClaims[i];
            for (let j = 0; j < group.items.length; j++) {
                if (selectedClaims.has(group.items[j].value)) {
                    group.items[j].disabled = true;
                }
            }
        }
        return newClaims;
    }

    const onRemoveClaim = (index: number) => {
        let available = form.getValues().claims[index].name;
        for (let i = 0; i < data.length; i++) {
            let group = data[i];
            for (let j = 0; j < group.items.length; j++) {
                if (group.items[j].value === available) {
                    group.items[j].disabled = false;
                }
            }
        }
        setData([...data]);
        form.removeListItem("claims", index);

    }
    if (isLoading) return <LoadingOverlay />
    return (
        <Stack justify="center" align="center">
            <Stack maw={1560} miw={width * 0.5}>
                <form onSubmit={settingsForm.onSubmit(updateSettings)}>
                    <Stack>
                        <Title>Authorisation</Title>
                        <VerificationAlert status={me!.verificationStatus} />
                        <Select
                            required
                            description="Method you'll be using to verify yourself at /token and /userinfo endpoints"
                            key={settingsForm.key('auth_method')}
                            {...settingsForm.getInputProps('auth_method')}
                            label="Authorisation method"
                            data={["Secret Basic", "Secret POST", "Private JWT", "Secret JWT"]}
                        />

                        <Textarea
                            resize="vertical"
                            description="Provide a 2048-bits public RSA key in PKCS#8 format"
                            label="Public RSA key"
                            placeholder="-----BEGIN PUBLIC KEY-----MIGfMA0GCSqGSIb3D...."
                            required
                            key={settingsForm.key('public_key')}
                            {...settingsForm.getInputProps('public_key')} />

                        <RedirectUrls
                            form={settingsForm}
                            addresses={addresses}
                            removeUrl={removeUrl} />


                        <Divider />
                        <Group justify="flex-end" align="flex-end">
                            <Button type="submit">Save</Button>
                        </Group>
                    </Stack>
                </form>

                <form onSubmit={form.onSubmit(restartVerification)}>
                    <Stack>

                        <Title order={2}>Documents</Title>
                        <Stack>
                            <Group align="flex-end" justify="flex-start" gap={6}>
                                <ActionIcon size="lg" disabled={!domainFile} onClick={() => domainFile && onDownload(domainFile)}><IconFileDownload /></ActionIcon>

                                <FileInput
                                    w={"93%"}
                                    required
                                    error={domainFileError && "Cannot be empty!"}
                                    value={domainFile}
                                    onChange={setDomainFile}
                                    accept="application/pdf,application/msword, application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                                    label="Proof of domain ownership"
                                    description="25MB max"
                                    leftSection={<IconWorldWww />} />



                            </Group>
                            <Group align="flex-end" justify="flex-start" gap={6}>
                                <ActionIcon size="lg" disabled={!domainFile} onClick={() => domainFile && onDownload(domainFile)}><IconFileDownload /></ActionIcon>

                                <FileInput
                                    w={"93%"}
                                    required
                                    error={featuresFileError && "Cannot be empty!"}
                                    value={featuresFile}
                                    onChange={setFeaturesFile}
                                    accept="application/pdf,application/msword, application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                                    label="Features description"
                                    description="25MB max"
                                    leftSection={<IconUpload />} /> </Group>

                        </Stack>
                    </Stack>

                    <Stack py={24}>
                        {me?.verificationStatus === "Verified" && (
                            <Alert variant="light" color="yellow" title="Be aware!" icon={<IconExclamationCircle />}
                            >By adding or modifing any of the scopes, we'll start the verification process again.</Alert>
                        )}

                    </Stack>


                    <Stack>
                        <Claims
                            claims={claims}
                            form={form}
                            data={data}
                            addNewClaim={addNewClaim}
                            onRemove={onRemoveClaim} />

                        <Divider py={12} />
                    </Stack>

                    <Group justify="flex-end" align="flex-end">
                        <Button type={"submit"}>Verify</Button>
                    </Group>

                </form>
            </Stack>

        </Stack>

    )


}

