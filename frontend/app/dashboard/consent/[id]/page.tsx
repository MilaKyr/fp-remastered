'use client';

import React from "react";
import dayjs from "dayjs";
import relativeTime from "dayjs/plugin/relativeTime";
import {
    Stack, Title, Avatar, Group,
    Text,
    Button,
    LoadingOverlay,
    Divider,
    Badge,
    Alert,
    ActionIcon,
    UnstyledButton,
    useComputedColorScheme,
} from "@mantine/core";
import { IconArrowLeft, IconClock, IconInfoCircle, IconPencil, IconSignature, IconX } from "@tabler/icons-react";
import { useParams, useRouter } from "next/navigation";
import { DatePicker } from '@mantine/dates';
import { AreaChart } from '@mantine/charts';
import InfoIcon from "@/app/components/InfoIcon";
import { useForm } from "@mantine/form";
import { Client, ConsentDetailAPI, deleteSharedClaims, getClient, getConsent, ResourceNotFoundError, revokeConsent, ServerError, setNewExpirationDate, UnauthorisedError } from "@/app/(auth)/utils";
import { decryptSharedProfile } from "@/app/actions/crypto";
import { ShowData, ShowPrevData } from "@/app/components/consent/ShowData";
import { modals } from "@mantine/modals";
import { nprogress } from "@mantine/nprogress";
import Link from "next/link";
import { base64Image } from "@/app/components/utils";
import { useColorScheme } from "@mantine/hooks";
dayjs.extend(relativeTime);


export default function ConsentPage() {
    const params = useParams<{ id: string }>();
    const consentId = params.id;
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    const router = useRouter();
    const [expirationDate, setExpirationDate] = React.useState<boolean>(false);
    const [isLoading, setLoading] = React.useState(true);
    const [consent, setConsent] = React.useState<ConsentDetailAPI>();
    const [client, setClient] = React.useState<Client>();

    let [selectedClaims, setSelectedClaims] = React.useState<Set<string>>(new Set());

    async function init() {
        try {
            let consent = await getConsent(consentId);
            const decrypted = await decryptSharedProfile(consent.originalProfile);
            if (decrypted) {
                consent.originalProfile = decrypted;
            }
            setConsent(consent);
            let scopes: string[] = [];
            let selected: string[] = [];

            Object.entries(consent.originalProfile).forEach(([key, value]) => {
                if (typeof key === "string") {
                    if (key === "address" && value.optional) {
                        addressForm.initialize({
                            country: value.value.country !== undefined,
                            city: value.value.city !== undefined,
                            street: value.value.street !== undefined,
                            street_number: value.value.street_number !== undefined
                        })
                    } else {
                        if (key !== "id" && key !== "category" && value.optional) {
                            selected.push(key);
                        }
                    }
                    scopes.push(key);
                }
            });
            const client = await getClient(consent.rp.id, scopes.join(" "));
            setClient(client);
            setSelectedClaims(new Set(selected));
            setLoading(false);

        } catch (error) {
            if (error instanceof UnauthorisedError) {
                router.replace(`/login?callbackUrl=/dashboard/consent/${consentId}`);
            } else if (error instanceof ResourceNotFoundError) {
                router.replace("/notFound")
            } else if (error instanceof ServerError) {
                router.replace("/Error")
            }
        }
    }

    React.useEffect(() => {
        init();
    }, [params.id]);

    const form = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            expire_at: '',
        }
    });

    const addressForm = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            country: false,
            city: false,
            street: false,
            street_number: false
        }
    });



    const openRevokeConsentModal = () =>
        modals.openConfirmModal({
            title: 'Revoke consent',
            centered: true,
            children: (
                <Text size="sm">
                    Are you sure you want to delete your consent? You'll no longer be able to login on {client?.rp.name} using current profile.
                </Text>
            ),
            labels: { confirm: 'Delete ny consent', cancel: "No don't delete it" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
                nprogress.start();
                try {
                    await revokeConsent(consentId);
                } finally {
                    await init();
                }
                await init();
                nprogress.complete();
            },
        });

    const submit = async (values: any) => {
        // revoke shared profile claims
        let revokedScopes: number[] = [];
        if (consent) {
            Object.entries(consent?.originalProfile).forEach(([key, value]) => {
                if (key !== "address" && !selectedClaims.has(key) && typeof value === "object" && value.optional) {
                    revokedScopes.push(value.id)
                }
            })
            let removeAddressFields = submitAddress(addressForm.values);
            try {
                await deleteSharedClaims(consentId, revokedScopes, removeAddressFields);
                if (form.values.expire_at.length > 0) {
                    dayjs(consent.expiresAt)
                    await setNewExpirationDate(consentId, form.values.expire_at);
                }

            } catch (err) {
            }
            finally {
                await init();
            }
        }
    }

    const submitAddress = (values: {
        country: boolean, city: boolean,
        street: boolean, street_number: boolean
    }): string[] => {
        // revoke shared profile claims
        let toRemove = [];
        if (!values.country) {
            toRemove.push("country");
        }
        if (!values.city) {
            toRemove.push("city");
        }
        if (!values.street) {
            toRemove.push("street");
        }
        if (!values.street_number) {
            toRemove.push("street_number");
        }
        return toRemove;
    }


    if (isLoading) return <LoadingOverlay />

    return (
        <>
            <form onSubmit={form.onSubmit(submit)}>
                <Group justify="space-between" align="center">
                    <Group align="center" gap={5}><Avatar src={consent && consent.rp.logo && base64Image(consent?.rp.logo)} /><Title>{consent?.rp.name}</Title></Group>
                    <Badge size="md" defaultChecked color={consent?.status === "Accepted" ? "#40c057" : "#868e96"}>{consent?.status === "Accepted" ? "Active" : "Revoked"}</Badge>
                </Group>
                <Divider my={20} />
                <Group mt={10}>
                    <Stack gap={10}>

                        {consent?.createdAt && <Group gap={6}><IconSignature size={20} /><Text>Granted {new Date(consent?.createdAt).toLocaleDateString()}</Text></Group>}
                        {consent?.expiresAt && expirationDate ? (
                            <Stack gap={6}>
                                <Group>
                                    <IconClock size={16} />
                                    <Text>Expires {consent?.expiresAt ? dayjs(consent?.expiresAt).from(dayjs()) : ''} ({new Date(consent?.expiresAt).toLocaleDateString()})</Text>
                                </Group>
                                <Group gap={2} w="100%" justify="flex-start" align="flex-start">

                                    <DatePicker
                                        minDate={dayjs().add(1, "day").toString()}
                                        defaultValue={new Date(consent?.expiresAt)}
                                        defaultDate={new Date(consent?.expiresAt)}
                                        key={form.key('expire_at')}
                                        {...form.getInputProps('expire_at')}
                                    />
                                    <ActionIcon onClick={() => setExpirationDate(!expirationDate)} variant="transparent">
                                        <IconX size={16} color="#c9c9c9" />
                                    </ActionIcon>
                                </Group>
                            </Stack>
                        ) : consent?.expiresAt && (
                            <Group gap={0}>
                                <Group>
                                    <IconClock size={16} />
                                    <Text>Expires {consent?.expiresAt ? dayjs(consent?.expiresAt).from(dayjs()) : ''} ({new Date(consent?.expiresAt).toLocaleDateString()})</Text>
                                </Group>
                                <Group gap={0} justify="flex-start">
                                    <UnstyledButton onClick={() => setExpirationDate(!expirationDate)} p={10}>
                                        <Group gap={3}>
                                            <IconPencil color="#228be6" size={16} />
                                        </Group>
                                    </UnstyledButton>
                                </Group>
                            </Group>
                        )}


                    </Stack>
                </Group>




                {consent && consent.accessHistory.length > 0 && (<Stack py={24}>
                    <Group gap={5}>
                        <Title order={3}>Access history</Title>
                        <InfoIcon iconSize={16}
                            label={"It counts every time a company asks for your data or you login via the SSO option."} />
                    </Group>
                    <AreaChart
                        h={300}
                        data={consent.accessHistory}
                        dataKey="date"
                        xAxisProps={{ angle: -10 }}
                        fillOpacity={0.48}
                        withGradient
                        series={[
                            { name: "count", color: 'indigo.6' },
                        ]}
                        curveType="linear"
                    />
                </Stack>)}
                {
                    consent?.status === "Accepted" ? (
                        <>

                            <Stack py={20}>
                                <Alert radius="md" variant={"light"} color={computedColorScheme === "light" ? "orange" : "yellow"} title="Important" icon={<IconInfoCircle />}>
                                    If you want to change the profile, you need to revoke consent and login on the {consent?.rp.name} website
                                </Alert>

                            </Stack>

                            {client && <ShowData
                                setSelectedClaims={setSelectedClaims}
                                client={client}
                                selectedProfile={consent?.originalProfile}
                                selectedClaims={selectedClaims}
                                addressForm={addressForm}
                            />
                            }
                        </>

                    ) : (
                        <>
                            <Alert radius="md" variant={"light"} color={computedColorScheme === "light" ? "#c2255c" :"pink"} title="Important" icon={<IconInfoCircle />}>
                                Below is the information you previously shared with {client?.rp.name}. To delete it from {client?.rp.name}, please contact them directly.
                            </Alert>

                            {client && consent?.originalProfile && <ShowPrevData
                                client={client}
                                selectedProfile={consent?.originalProfile}
                                selectedClaims={selectedClaims}
                            />}
                        </>

                    )
                }

                <Group pt={48} justify="space-between" align="center">
                    <Button
                        component={Link}
                        href={{ pathname: '/dashboard/consents' }}
                        variant="subtle"
                    ><IconArrowLeft />Back to all consents</Button>
                    {consent?.status === "Accepted" && (
                        <Group justify="flex-end" align="center">
                            <Button onClick={() => openRevokeConsentModal()} variant="outline" color="red">Revoke consent</Button>
                            <Button type="submit">Save changes</Button>
                        </Group>
                    )}

                </Group>


            </form>
        </>
    )
}