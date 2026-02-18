'use client';
import dayjs from "dayjs";
import relativeTime from "dayjs/plugin/relativeTime";
import {
    Text, Table, Avatar, Group, Button, Center, UnstyledButton, ActionIcon,
    LoadingOverlay,
    Stack,
    Title
} from "@mantine/core";
import { IconBan, IconCancel, IconCheck, IconChevronDown, IconChevronUp, IconEdit, IconSelector, IconX } from "@tabler/icons-react";
import { ConsentAPI, getConsents, ResourceNotFoundError, revokeConsent, ServerError, UnauthorisedError } from "@/app/(auth)/utils";
import React from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { DangerAction, DangerButton } from "../buttons/DangerButton";
import { nprogress } from "@mantine/nprogress";
dayjs.extend(relativeTime);

interface RevokeConsent {
    id: string;
    index: number;
}

interface ThProps {
    children: React.ReactNode;
    reversed: boolean;
    sorted: boolean;
    onSort: () => void;
}


function Th({ children, reversed, sorted, onSort }: ThProps) {
    const Icon = sorted ? (reversed ? IconChevronUp : IconChevronDown) : IconSelector;
    return (
        <Table.Th >
            <UnstyledButton onClick={onSort} >
                <Group justify="space-between">
                    <Text fw={500} fz="sm">
                        {children}
                    </Text>
                    <Center >
                        <Icon size={16} stroke={1.5} />
                    </Center>
                </Group>
            </UnstyledButton>
        </Table.Th>
    );
}


function sortData(
    data: ConsentAPI[],
    payload: { sortBy: keyof ConsentAPI; reversed: boolean; }
) {
    const { sortBy } = payload;

    const sorted = [...data].sort((a, b) => {
        if (payload.reversed) {
            if (sortBy === 'createdAt' || sortBy === 'expiresAt') {
                return new Date(b[sortBy]).valueOf() - new Date(a[sortBy]).valueOf();
            }
            if (sortBy === "rp") {
                return (a[sortBy].name).localeCompare(b[sortBy].name);
            }
            return b[sortBy]!.localeCompare(a[sortBy]!);
        }
        if (sortBy === 'createdAt' || sortBy === 'expiresAt') {
            return new Date(a[sortBy]).valueOf() - new Date(b[sortBy]).valueOf();
        }
        if (sortBy === "rp") {
            return (a[sortBy].name).localeCompare(b[sortBy].name);
        }
        a 
        return a[sortBy]!.localeCompare(b[sortBy]!);
    });

    return sorted;
}



export default function ConsentsTable() {
    const router = useRouter();
    const [consents, setConsents] = React.useState<ConsentAPI[]>([]);
    const [sortedData, setSortedData] = React.useState<ConsentAPI[]>([]);
    const selected = React.useRef<RevokeConsent | undefined>(null);
    const [sortBy, setSortBy] = React.useState<keyof ConsentAPI | null>(null);
    const [reverseSortDirection, setReverseSortDirection] = React.useState(false);
    const [isLoading, setLoading] = React.useState(true);

    async function init() {

        try {
            const consents = await getConsents();
            setConsents(consents);
            setSortedData(consents);
            setLoading(false);
        } catch (error) {
            if (error instanceof UnauthorisedError) {
                router.replace(`/login?callbackUrl=/dashboard/consents`);
            } else if (error instanceof ResourceNotFoundError) {
                router.replace("/notFound")
            } else if (error instanceof ServerError) {
                router.replace("/Error")
            }
        }
    }


    React.useEffect(() => {
        nprogress.start();
        init();
        nprogress.complete();
    }, [])

    const select = (index: number, id: string) => {
        selected.current = { id, index };
        open();
    }

    const revoke = async () => {
        nprogress.start();
        if (selected.current) {
            await revokeConsent(selected.current.id);
            init();
        }
        nprogress.complete();
    }

    const setSorting = (field: keyof ConsentAPI) => {
        if (consents && consents.length > 0) {
            const reversed = field === sortBy ? !reverseSortDirection : false;
            setReverseSortDirection(reversed);
            setSortBy(field);
            setSortedData(sortData(consents, { sortBy: field, reversed }));
        }

    };

    const rows = sortedData.map((consent, index) => (
        <Table.Tr key={consent.id}>
            <Table.Td>
                <UnstyledButton component={Link} href={`/dashboard/consent/${consent.id}`}>
                    <Group><Avatar
                        name={consent.rp.name}
                        src={`data:image/jpeg;base64,${consent.rp.logo}`} />
                        <Text>{consent.rp.name}</Text>
                    </Group>
                </UnstyledButton>
            </Table.Td>
            <Table.Td>{new Date(consent.createdAt).toLocaleDateString()}</Table.Td>
            <Table.Td>
                <Group gap={3}>{consent.status == 'Accepted' ? <IconCheck size={18} color={"green"} /> :
                    consent.status == 'Denied' ? <IconBan size={18} color={"red"} /> : <IconX size={18} color={"red"} />}<Text size={'sm'}>{consent.status}</Text></Group>
            </Table.Td>
            <Table.Td>{
                consent.expiresAt ? dayjs(consent.expiresAt).from(dayjs('2026-01-26')) : ''}</Table.Td>
            <Table.Td>

                {consent.status === 'Accepected' ? (
                    <>
                        <Group visibleFrom="sm">
                            <Button
                                component={Link} href={{ pathname: `/dashboard/consent/${consent.id}` }}>
                                Edit </Button>

                            <DangerButton
                                modalButtonLabel="I want to revoke"
                                description="If you revoke it, you would need to authorise yourselfe some other way!"
                                modalTitle=""
                                onClick={revoke}
                                buttonLabel="Revoke"
                            />
                        </Group>

                        <Group hiddenFrom="sm">
                            <ActionIcon
                                component={Link} href={{ pathname: `/dashboard/consent/${consent.id}` }}>
                                <IconEdit /> </ActionIcon>


                            <DangerAction
                                modalButtonLabel="I want to revoke"
                                description="If you revoke it, you would need to authorise yourself some other way!"
                                modalTitle=""
                                onClick={() => select(index, consent.id)}
                                buttonLabel="Revoke"
                                Icon={<IconCancel />}
                            />
                        </Group>
                    </>
                ) : null}

            </Table.Td>
        </Table.Tr>
    )
    )

    if (isLoading) return <LoadingOverlay />
    return consents && consents.length > 0 ? (
        <>
            <Table verticalSpacing="xs" miw={700} >
                <Table.Thead>
                    <Table.Tr>
                        <Th
                            sorted={sortBy === 'rp'}
                            reversed={reverseSortDirection}
                            onSort={() => setSorting('rp')}
                        >
                            Company
                        </Th>
                        <Th
                            sorted={sortBy === 'createdAt'}
                            reversed={reverseSortDirection}
                            onSort={() => setSorting('createdAt')}
                        >Date
                        </Th>
                        <Th
                            sorted={sortBy === 'status'}
                            reversed={reverseSortDirection}
                            onSort={() => setSorting('status')}>
                            Status
                        </Th>
                        <Th
                            sorted={sortBy === 'expiresAt'}
                            reversed={reverseSortDirection}
                            onSort={() => setSorting('expiresAt')}>
                            Expiries in
                        </Th>
                        <Table.Th></Table.Th>
                    </Table.Tr>
                </Table.Thead>
                <Table.Tbody>
                    {rows}
                </Table.Tbody>
            </Table>
        </>
    ) : (
        <Stack justify="center" align="center" my={25}>
            <Title order={5} c="dimmed">You have no consents yet...</Title>
        </Stack>
    )
}
