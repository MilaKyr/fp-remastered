import { getAuthorisation, getDomainFile, getFeaturesFile, getMyScopes, updateScopes } from "@/app/business/requests";
import { Title, Text, ActionIcon, Group, Button, TextInput, Select, Tooltip, Switch, Stack, Alert, FileInput, Divider, useComputedColorScheme, Fieldset } from "@mantine/core";
import { useForm } from "@mantine/form";
import { randomId, useDisclosure } from "@mantine/hooks";
import { IconExclamationCircle, IconFileDownload, IconTrash, IconUpload } from "@tabler/icons-react";
import React from "react";
import LoadingOverlay from "../LoadingOverlay";
import { ClientCredentials } from "@/app/business/types";
import { notifications } from "@mantine/notifications";
import { UnauthorisedError } from "../errorTypes";
import { getScopeIds } from "@/app/(auth)/utils";
import { WretchResponse } from "wretch";
import { useRouter } from "next/navigation";
import { ClientContext } from "@/app/contexts";

export const Claims = () => {
    const me = React.useContext(ClientContext);
    const [authInfo, setAuthInfo] = React.useState<ClientCredentials | undefined>();
    const router = useRouter();
    const [isLoading, setLoading] = React.useState(true);
    const [domainFile, setDomainFile] = React.useState<File | null>(null);
    const [domainFileError, { toggle: domainToggle }] = useDisclosure(false);
    const [featuresFileError, { toggle: featureToggle }] = useDisclosure(false);
    const [featuresFile, setFeaturesFile] = React.useState<File | null>(null);
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true })
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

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

    const form = useForm({
        mode: 'controlled',
        initialValues: {
            claims: [
                { name: '', purpose: '', mandatory: false, key: randomId() },
            ],
        },
    });


    const restartVerification = async (values: {
        claims: {
            key: string; purpose: string; mandatory: boolean; name: string;
        }[]
    }) => {

        try {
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
            if (status) {
                await init();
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

    async function init() {
        const authInfo = await getAuthorisation();
        const scopes = await getMyScopes();
        let newClaims = disableUsedClaims(new Set(scopes.map(value => (value.scope_type))));
        setData(newClaims);
        setAuthInfo(authInfo);
        try {
            let domainRes = await getDomainFile();
            setDomainFile(await getFile(domainRes, "domain.pdf") || null)
        } catch (error) { }
        try {
            let featuresRes = await getFeaturesFile();
            setFeaturesFile(await getFile(featuresRes, "FeaturesDescription.pdf") || null);
        } catch (error) { }

        form.initialize({
            claims: scopes.map(value => ({
                key: `${value.key}`, purpose: value.purpose,
                mandatory: !value.optional, name: value.scope_type
            })),
        });
        setLoading(false);
    }

    const uploadDocuments = async () => {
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
        await sendFile(domainFile, "domain");
        await sendFile(featuresFile, "features");
    }

    React.useEffect(() => {
        init();
    }, [])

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

    const addNewClaim = () => {
        let selectedClaims = new Set(form.getValues().claims.map((item) => item.name));
        setData([...disableUsedClaims(selectedClaims)]);
        form.insertListItem('claims', { name: '', purpose: '', mandatory: false, key: randomId() });
    }

    const claims = form.getValues().claims.map((item) => item.key);

    if (isLoading) return <LoadingOverlay />
    return (
        <>
            <form onSubmit={form.onSubmit(restartVerification)}>
                <Fieldset legend="Documents">
                    <Stack>
                        <Group align="center" justify="flex-start" gap={6}>
                            <FileInput
                                w={"50%"}
                                required
                                error={domainFileError && "Cannot be empty!"}
                                value={domainFile}
                                onChange={setDomainFile}
                                accept="application/pdf,application/msword, application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                                label="Proof of domain ownership"
                                description={<Text size="xs" c={dimmed}>25MB max</Text>}
                                leftSection={<IconUpload aria-label="Upload file" />} />

                            <Stack mt={45}>
                                <ActionIcon size="lg" disabled={!domainFile} onClick={() => domainFile && onDownload(domainFile)}><IconFileDownload aria-label="Download file" /></ActionIcon>
                            </Stack>

                        </Group>
                        <Group align="center" justify="flex-start" gap={6}>

                            <FileInput
                                w={"50%"}
                                required
                                error={featuresFileError && "Cannot be empty!"}
                                value={featuresFile}
                                onChange={setFeaturesFile}
                                accept="application/pdf,application/msword, application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                                label="Features description"
                                description={<Text size="xs" c={dimmed}>25MB max</Text>}
                                leftSection={<IconUpload aria-label="Upload file" />} />
                            <Stack mt={45}><ActionIcon size="lg" disabled={!domainFile} onClick={() => domainFile && onDownload(domainFile)}><IconFileDownload aria-label="Download file" /></ActionIcon></Stack>

                        </Group>
                        <Group align="center" justify="flex-end">
                            <Button type="submit">Save</Button>
                        </Group>
                    </Stack>
                </Fieldset>
            </form>



            <form onSubmit={form.onSubmit(uploadDocuments)}>
                <Fieldset legend="Scope">
                    <Text size="sm" c={dimmed}>Add the claims you want to have access to. The purpose will be visible to the user.</Text>
                    <Stack py={24}>
                        {authInfo?.verificationStatus === "Verified" && (
                            <Alert variant="light" color="yellow" title="Be aware!" icon={<IconExclamationCircle aria-label="Important information icon" />}
                            >By adding or modifing any of the scopes, we'll start the verification process again.</Alert>
                        )}

                    </Stack>
                    <Stack w={"100%"} >


                        {claims.map((id, index) => (
                            <Fieldset legend={`${claims[index]}`} styles={{
                                root: { borderColor: "transparent", padding: 0 },
                                legend: { color: "#242424" },
                            }}>
                                <Group key={id} align="end">
                                    <Group gap={60} justify="space-between" align="center" >
                                        <ActionIcon
                                            mt={20}
                                            onClick={() => onRemoveClaim(index)}
                                            variant="subtle"
                                            color="red">
                                            <IconTrash aria-label="Delete icon" />
                                        </ActionIcon>

                                        <Select
                                            comboboxProps={{ shadow: 'md' }}
                                            data={data}
                                            required label="Claim"
                                            key={form.key(`claims.${index}.name`)}
                                            {...form.getInputProps(`claims.${index}.name`)} />
                                    </Group>

                                    <TextInput required label="Purpose"
                                        key={form.key(`claims.${index}.purpose`)}
                                        {...form.getInputProps(`claims.${index}.purpose`)} />
                                    <Tooltip label={form.getValues().claims[index].mandatory ? "You must provide justification in the documents" : "User can opt-out"} refProp="rootRef">
                                        <Switch label="Mandatory"
                                            size="sm"
                                            labelPosition="left"
                                            key={form.key(`claims.${index}.mandatory`)}
                                            {...form.getInputProps(`claims.${index}.mandatory`, { type: "checkbox" })}
                                        />
                                    </Tooltip>
                                </Group>
                            </Fieldset>
                        ))}
                    </Stack>
                    <Group py={24}>
                        <Button
                            variant="outline"
                            onClick={addNewClaim}>
                            Add claim
                        </Button>
                    </Group>
                    <Divider py={12} />

                    <Group justify="flex-end" align="flex-end">
                        <Button type={"submit"}>Verify</Button>
                    </Group>
                </Fieldset>
            </form>
        </>
    )
}
