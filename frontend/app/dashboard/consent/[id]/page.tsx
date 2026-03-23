'use client';

import React from "react";
import dayjs from "dayjs";
import relativeTime from "dayjs/plugin/relativeTime";
import {
    Stack, Title, Avatar, Group,
    Text,
    Button,
    LoadingOverlay,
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
import InfoIcon from "@/app/components/infoIcon/InfoIcon";
import { useForm } from "@mantine/form";
import { UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/components/errorTypes";
import { Client, getClient, getConsent, updateExpiration } from "@/app/(auth)/utils";
import { ConsentDetailAPI } from "@/app/components/consent/types";
import { decryptSharedProfile } from "@/app/actions/crypto";
import { ShowPrevData } from "@/app/components/consent/ShowData";
import Link from "next/link";
import { base64Image } from "@/app/components/utils";
import { SharedClaims } from "@/app/components/consent/SharedData";
dayjs.extend(relativeTime);

/**
 * Renders the consent page
 */
export default function ConsentPage() {
    // get consent ID from URL params
    const params = useParams<{ id: string }>();
    const consentId = params.id;
    // current color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // router for navigation
    const router = useRouter();
    // consent expiration date
    const [expirationDate, setExpirationDate] = React.useState<boolean>(false);
    // indicator if data is laoded
    const [isLoading, setLoading] = React.useState(true);
    // consent information
    const [consent, setConsent] = React.useState<ConsentDetailAPI>();
    // RP information
    const [client, setClient] = React.useState<Client>();

    // initialises by fetching the consent, decryprt original snapshot data
    async function init() {
        try {
            let consent = await getConsent(consentId);
            const decrypted = await decryptSharedProfile(consent.originalProfile);
            if (decrypted) {
                consent.originalProfile = decrypted;
            }
            setConsent(consent);
            let scopes: string[] = [];
            Object.keys(consent.originalProfile).forEach((key) => {
                if (typeof key === "string") {
                    scopes.push(key);
                }
            });

            const client = await getClient(consent.rp.id, scopes.join(" "));
            setClient(client);
        } catch (error) {
            if (error instanceof UnauthorisedError) {
                router.replace(`/login?callbackUrl=/dashboard/consent/${consentId}`);
            } else if (error instanceof ResourceNotFoundError) {
                router.replace("/notFound")
            } else if (error instanceof ServerError) {
                router.replace("/Error")
            }
        } finally {
            setLoading(false);
            setExpirationDate(false);
        }
    }

    React.useEffect(() => {
        init();
    }, [params.id]);

    // form to change consent expiration date
    const form = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            expire_at: '',
        }
    });


    // changes expiration date
    const setExpiration = async (values: { expire_at: string }) => {
        let status = await updateExpiration(consentId, values.expire_at);
        if (status === "success") {
            await init();
        }
    }

    // loading overlay during data fetching
    if (isLoading || !client) return <LoadingOverlay />
    return (
        <>
            <Group justify="space-between" align="center">
                <Button
                    component={Link}
                    leftSection={<IconArrowLeft aria-label="Left arrow icon" />}
                    href={{ pathname: '/dashboard/consents' }}
                    variant="subtle"
                >Back to all consents</Button>
                <Group align="center" gap={5}><Avatar alt={`${consent?.rp.name} logo`} src={consent && consent.rp.logo && base64Image(consent?.rp.logo)} /><Title>{consent?.rp.name}</Title></Group>
                <Badge role="heading" aria-level={2} size="md" defaultChecked color={consent?.status === "Accepted" ? "#40c057" : "#868e96"}>{consent?.status === "Accepted" ? "Active" : "Revoked"}</Badge>
            </Group>

            <Stack pt={20}>
                <Group gap={5}>
                    <Title order={3}>Access &  History</Title>
                    <InfoIcon iconSize={16}
                        label={"It counts every time a company asks for your data or you login via the SSO option."} />
                </Group>

                {consent && consent.accessHistory.length > 0 && (<Stack py={24}>

                    <AreaChart
                        visibleFrom="sm"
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
                    <AreaChart
                        hiddenFrom="sm"
                        h={700}
                        data={consent.accessHistory}
                        dataKey="date"
                        xAxisProps={{ angle: -10 }}
                        fillOpacity={0.48}
                        withGradient
                        series={[
                            { name: "count", color: 'indigo.6' },
                        ]}
                        orientation="vertical"
                        curveType="linear"
                    />
                </Stack>)}

                <Stack>
                    <Stack>

                        <Group mt={10}>


                            <Stack gap={10}>

                                {consent?.createdAt && <Group gap={6}><IconSignature size={20} aria-label="Icon signature" /><Text>Granted {new Date(consent?.createdAt).toLocaleDateString()}</Text></Group>}
                                {consent?.expiresAt && expirationDate ? (
                                    <form onSubmit={form.onSubmit(setExpiration)}>
                                        <Stack gap={6}>

                                            <Group gap={10}>
                                                <IconClock size={16} aria-label="Icon clock" />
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
                                                <ActionIcon aria-label="Close date selection tab" onClick={() => setExpirationDate(!expirationDate)} variant="transparent">
                                                    <IconX size={16} color="#c9c9c9" aria-label="Icon close" />
                                                </ActionIcon>
                                            </Group>
                                            <Button type="submit">Save changes</Button>
                                        </Stack>
                                    </form>
                                ) : consent?.expiresAt && (
                                    <Group gap={0}>
                                        <Group gap={10}>
                                            <IconClock size={16} aria-label="Icon clock" />
                                            <Text>Expires {consent?.expiresAt ? dayjs(consent?.expiresAt).from(dayjs()) : ''} ({new Date(consent?.expiresAt).toLocaleDateString()})</Text>
                                        </Group>
                                        {consent.status === "Accepted" && (
                                            <Group gap={0} py={24} justify="flex-start">
                                                <UnstyledButton onClick={() => setExpirationDate(!expirationDate)} p={10}>
                                                    <Group gap={3}>
                                                        <IconPencil color="#228be6" size={16} aria-label="Icon pencil" />
                                                    </Group>
                                                </UnstyledButton>
                                            </Group>

                                        )}

                                    </Group>
                                )}
                            </Stack>
                        </Group>
                    </Stack>

                </Stack>


                <Stack>
                    {
                        consent?.status === "Accepted" ? (
                            <SharedClaims
                                id={consentId}
                                scopes={client?.scopes}
                                onRevokeAll={init}
                            />

                        ) : (
                            <>
                                <Alert radius="md" variant={"light"} color={computedColorScheme === "light" ? "#c2255c" : "pink"} title="Important" icon={<IconInfoCircle />}>
                                    Below is the information you previously shared with {client?.rp.name}. To delete it from {client?.rp.name}, please contact them directly.
                                </Alert>

                                {consent?.originalProfile && <ShowPrevData
                                    id={consentId}
                                    client={client}
                                    selectedProfile={consent?.originalProfile}
                                />}
                            </>

                        )
                    }
                </Stack>
            </Stack>


        </>
    )
}